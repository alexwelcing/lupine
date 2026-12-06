use crate::config::{RootConfig, ScannerConfig, SphereConfig};
use crate::graph::{Edge, EdgeKind, Node, NodeKind, Provenance, Sphere, Status};
use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use walkdir::WalkDir;

pub struct ScanResult {
    pub spheres: Vec<Sphere>,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

pub struct Scanner {
    config: ScannerConfig,
    project_root: PathBuf,
}

impl Scanner {
    pub fn new(config: ScannerConfig, project_root: impl AsRef<Path>) -> Self {
        Self {
            config,
            project_root: project_root.as_ref().to_path_buf(),
        }
    }

    pub fn scan(&self) -> Result<ScanResult> {
        let mut spheres = Vec::new();
        let mut nodes = Vec::new();
        let mut edges = Vec::new();

        // Always seed the default spheres first so the graph has a baseline.
        for sphere in ScannerConfig::default_spheres() {
            spheres.push(sphere.clone());
            nodes.push(Node {
                id: Node::stable_id(&sphere.id, NodeKind::Sphere, &sphere.id),
                sphere_id: sphere.id.clone(),
                kind: NodeKind::Sphere,
                name: sphere.name.clone(),
                uri: None,
                config_hash: None,
                content: Some(serde_json::to_string(&sphere)?),
                status: Status::Active,
                provenance: Provenance::Declared,
                owner_profile: None,
                updated_at: None,
            });
        }

        // Merge user-configured sphere metadata (name/description/color/priority)
        let mut sphere_meta: HashMap<String, SphereConfig> = HashMap::new();
        for (id, cfg) in &self.config.spheres {
            sphere_meta.insert(id.clone(), cfg.clone());
        }

        // Apply user overrides to default spheres
        for sphere in &mut spheres {
            if let Some(cfg) = sphere_meta.get(&sphere.id) {
                if !cfg.name.is_empty() {
                    sphere.name = cfg.name.clone();
                }
                if !cfg.description.is_empty() {
                    sphere.description = cfg.description.clone();
                }
                if !cfg.color.is_empty() {
                    sphere.color = cfg.color.clone();
                }
                sphere.priority = cfg.priority;
            }
        }

        // Rebuild sphere nodes with possibly overridden metadata
        nodes.retain(|n| n.kind != NodeKind::Sphere);
        for sphere in &spheres {
            nodes.push(Node {
                id: Node::stable_id(&sphere.id, NodeKind::Sphere, &sphere.id),
                sphere_id: sphere.id.clone(),
                kind: NodeKind::Sphere,
                name: sphere.name.clone(),
                uri: None,
                config_hash: None,
                content: Some(serde_json::to_string(&sphere)?),
                status: Status::Active,
                provenance: Provenance::Declared,
                owner_profile: None,
                updated_at: None,
            });
        }

        // Scan each configured sphere
        for (sphere_id, sphere_cfg) in &self.config.spheres {
            let mut seen_ids = HashSet::new();
            let mut sphere_nodes = Vec::new();
            let mut sphere_edges = Vec::new();

            for root in &sphere_cfg.roots {
                let (root_nodes, mut root_edges) = self.scan_root(sphere_id, root)?;
                for node in root_nodes {
                    seen_ids.insert(node.id.clone());
                    sphere_nodes.push(node);
                }
                sphere_edges.append(&mut root_edges);
            }

            // Add belongs_to edges from each non-sphere node to its sphere node
            let sphere_node_id = Node::stable_id(sphere_id, NodeKind::Sphere, sphere_id);
            for node in &sphere_nodes {
                if node.kind == NodeKind::Sphere {
                    continue;
                }
                let edge_id = Edge::stable_id(&node.id, &sphere_node_id, EdgeKind::BelongsTo);
                if !seen_ids.contains(&edge_id) {
                    sphere_edges.push(Edge {
                        id: edge_id.clone(),
                        src_id: node.id.clone(),
                        dst_id: sphere_node_id.clone(),
                        kind: EdgeKind::BelongsTo,
                        provenance: Provenance::Inferred,
                        metadata: None,
                        updated_at: None,
                    });
                    seen_ids.insert(edge_id);
                }
            }

            nodes.append(&mut sphere_nodes);
            edges.append(&mut sphere_edges);
        }

        // Declared edges from config
        for (_sphere_id, sphere_cfg) in &self.config.spheres {
            for rule in &sphere_cfg.edges {
                // For now, only support node:// refs in declared rules.
                if let (Some(src), Some(dst)) =
                    (parse_node_ref(&rule.from_pattern), parse_node_ref(&rule.to))
                {
                    let kind = EdgeKind::from_str(&rule.kind).unwrap_or(EdgeKind::DependsOn);
                    let provenance = rule
                        .provenance
                        .as_deref()
                        .and_then(|p| Provenance::from_str(p).ok())
                        .unwrap_or(Provenance::Declared);
                    edges.push(Edge {
                        id: Edge::stable_id(&src, &dst, kind),
                        src_id: src,
                        dst_id: dst,
                        kind,
                        provenance,
                        metadata: None,
                        updated_at: None,
                    });
                }
            }
        }

        Ok(ScanResult {
            spheres,
            nodes,
            edges,
        })
    }

    fn scan_root(&self, sphere_id: &str, root: &RootConfig) -> Result<(Vec<Node>, Vec<Edge>)> {
        let mut nodes = Vec::new();
        let mut edges = Vec::new();

        let configured_path = expand_tilde(&root.path);
        let configured_path_is_absolute = configured_path.is_absolute();
        let root_path = if configured_path_is_absolute {
            configured_path
        } else {
            self.project_root.join(&configured_path)
        };

        if has_reserved_component(Path::new(&root.path))
            || has_reserved_component(&root_path)
            || path_contains_symlink(
                &root_path,
                (!configured_path_is_absolute).then_some(self.project_root.as_path()),
            )
        {
            anyhow::bail!("excluded scan root: {}", root.path);
        }

        if !root_path.exists() {
            if root.required {
                anyhow::bail!(
                    "required scan root does not exist: {} (refusing a partial scan that could prune indexed nodes)",
                    root_path.display()
                );
            }
            tracing::warn!("scan root does not exist: {}", root_path.display());
            return Ok((nodes, edges));
        }

        let root_kind = NodeKind::from_str(&root.kind).unwrap_or(NodeKind::File);

        // Persist configured, portable identities instead of checkout-specific
        // absolute paths. The filesystem path remains the source of truth for IO.
        let root_uri = portable_uri(&root.path, &root_path, &root_path)?;
        let root_id = Node::stable_id(sphere_id, root_kind, &root_uri);
        let root_name = root.name.clone().unwrap_or_else(|| {
            root_path
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| root.path.clone())
        });
        let root_hash = if root_path.is_file() {
            Some(hash_file(&root_path)?)
        } else {
            None
        };
        nodes.push(Node {
            id: root_id.clone(),
            sphere_id: sphere_id.to_string(),
            kind: root_kind,
            name: root_name,
            uri: Some(root_uri),
            config_hash: root_hash,
            content: None,
            status: Status::Active,
            provenance: Provenance::Scanned,
            owner_profile: None,
            updated_at: None,
        });

        if !root.recursive && root_path.is_dir() {
            // Only list immediate children
            for entry in std::fs::read_dir(&root_path)? {
                let entry = entry?;
                let path = entry.path();
                let relative = path.strip_prefix(&root_path).unwrap_or(&path);
                let file_type = entry.file_type()?;
                if file_type.is_symlink()
                    || should_ignore(relative, &root.ignore_patterns, file_type.is_file())
                {
                    continue;
                }
                if path.is_file() && root.include_files {
                    let uri = portable_uri(&root.path, &root_path, &path)?;
                    nodes.push(self.path_to_node(sphere_id, &path, NodeKind::File, uri)?);
                } else if path.is_dir() && root.include_dirs {
                    let uri = portable_uri(&root.path, &root_path, &path)?;
                    nodes.push(self.path_to_node(sphere_id, &path, NodeKind::Directory, uri)?);
                }
            }
        } else if root.recursive && root_path.is_dir() {
            let mut walker = WalkDir::new(&root_path);
            if let Some(d) = root.max_depth {
                walker = walker.max_depth(d);
            }
            for entry in walker.into_iter().filter_entry(|entry| {
                let relative = entry
                    .path()
                    .strip_prefix(&root_path)
                    .unwrap_or(entry.path());
                !entry.file_type().is_symlink()
                    && !should_ignore(relative, &root.ignore_patterns, entry.file_type().is_file())
            }) {
                let entry = entry?;
                let path = entry.path();
                if path == root_path {
                    continue;
                }
                let _depth = entry.depth();
                let kind = if path.is_file() {
                    if !root.include_files {
                        continue;
                    }
                    NodeKind::File
                } else if path.is_dir() {
                    if !root.include_dirs {
                        continue;
                    }
                    NodeKind::Directory
                } else {
                    continue;
                };

                let uri = portable_uri(&root.path, &root_path, path)?;
                let node = self.path_to_node(sphere_id, path, kind, uri)?;
                // Add parent edge for directories/files to their parent directory.
                // If the parent is the scan root, link to the root node instead of a
                // non-existent directory node.
                if let Some(parent) = path.parent() {
                    let parent_id = if parent == root_path {
                        root_id.clone()
                    } else {
                        let parent_uri = portable_uri(&root.path, &root_path, parent)?;
                        Node::stable_id(sphere_id, NodeKind::Directory, &parent_uri)
                    };
                    if parent_id != node.id {
                        edges.push(Edge {
                            id: Edge::stable_id(&node.id, &parent_id, EdgeKind::BelongsTo),
                            src_id: node.id.clone(),
                            dst_id: parent_id,
                            kind: EdgeKind::BelongsTo,
                            provenance: Provenance::Inferred,
                            metadata: None,
                            updated_at: None,
                        });
                    }
                }
                nodes.push(node);
            }
        }

        Ok((nodes, edges))
    }

    fn path_to_node(
        &self,
        sphere_id: &str,
        path: &Path,
        kind: NodeKind,
        uri: String,
    ) -> Result<Node> {
        let name = path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| uri.clone());
        let config_hash = if path.is_file() {
            Some(hash_file(path)?)
        } else {
            None
        };
        Ok(Node {
            id: Node::stable_id(sphere_id, kind, &uri),
            sphere_id: sphere_id.to_string(),
            kind,
            name,
            uri: Some(uri),
            config_hash,
            content: None,
            status: Status::Active,
            provenance: Provenance::Scanned,
            owner_profile: None,
            updated_at: None,
        })
    }
}

fn portable_uri(configured_root: &str, root_path: &Path, path: &Path) -> Result<String> {
    let base = configured_root.replace('\\', "/");
    if path == root_path {
        return Ok(base.trim_end_matches('/').to_string());
    }

    let relative = path.strip_prefix(root_path).with_context(|| {
        format!(
            "derive portable URI for {} relative to {}",
            path.display(),
            root_path.display()
        )
    })?;
    let suffix = relative
        .components()
        .map(|component| component.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/");
    Ok(format!("{}/{}", base.trim_end_matches('/'), suffix))
}

const MAX_HASH_BYTES: u64 = 5 * 1024 * 1024; // 5 MiB

fn hash_file(path: &Path) -> Result<String> {
    let metadata = std::fs::metadata(path)
        .with_context(|| format!("read metadata for hashing: {}", path.display()))?;
    if metadata.len() > MAX_HASH_BYTES {
        // For large files, hash size + mtime so drift detection still works for changes
        // without reading the whole file.
        let mtime = metadata
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let input = format!("{}:{}", metadata.len(), mtime);
        let digest = Sha256::digest(input.as_bytes());
        return Ok(format!("meta:{}", hex::encode(digest)));
    }
    let bytes = std::fs::read(path)
        .with_context(|| format!("read file for hashing: {}", path.display()))?;
    let digest = Sha256::digest(&bytes);
    Ok(hex::encode(digest))
}

fn expand_tilde(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/") {
        dirs::home_dir()
            .map(|h| h.join(rest))
            .unwrap_or_else(|| PathBuf::from(path))
    } else {
        PathBuf::from(path)
    }
}

const SKIP_EXTENSIONS: &[&str] = &[
    "pyc", "pyo", "pyd", "so", "dylib", "dll", "exe", "bin", "o", "a", "png", "jpg", "jpeg", "gif",
    "webp", "bmp", "ico", "svg", "mp4", "mov", "avi", "mkv", "webm", "mp3", "wav", "ogg", "flac",
    "zip", "tar", "gz", "bz2", "xz", "7z", "rar", "ttf", "otf", "woff", "woff2", "eot", "db-shm",
    "db-wal",
];

fn should_ignore(path: &Path, patterns: &[String], is_file: bool) -> bool {
    let default_ignores = [
        ".git",
        ".worktrees",
        ".env",
        "node_modules",
        "target",
        "__pycache__",
        ".venv",
        "venv",
        ".idea",
        ".vscode",
        "logs",
        "workspaces",
        "attachments",
    ];
    let all_patterns: Vec<_> = default_ignores
        .iter()
        .map(|s| s.to_string())
        .chain(patterns.iter().cloned())
        .collect();

    for name in normalized_components(path) {
        let lowercase_name = name.to_ascii_lowercase();
        if lowercase_name == ".worktrees" || lowercase_name.starts_with(".env") {
            return true;
        }
        for pattern in &all_patterns {
            if lowercase_name == pattern.replace('\\', "/").to_ascii_lowercase() {
                return true;
            }
        }
    }

    if is_file {
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            let ext_lower = ext.to_lowercase();
            if SKIP_EXTENSIONS.contains(&ext_lower.as_str()) {
                return true;
            }
        }
    }

    false
}

fn normalized_components(path: &Path) -> Vec<String> {
    path.to_string_lossy()
        .split(['/', '\\'])
        .filter(|component| !component.is_empty())
        .map(str::to_owned)
        .collect()
}

fn has_reserved_component(path: &Path) -> bool {
    normalized_components(path).into_iter().any(|component| {
        let component = component.to_ascii_lowercase();
        component == ".worktrees"
            || component.starts_with(".env")
            || matches!(component.as_str(), "logs" | "workspaces" | "attachments")
    })
}

fn path_contains_symlink(path: &Path, boundary: Option<&Path>) -> bool {
    for ancestor in path.ancestors() {
        if std::fs::symlink_metadata(ancestor)
            .is_ok_and(|metadata| metadata.file_type().is_symlink())
        {
            return true;
        }
        if boundary == Some(ancestor) {
            break;
        }
    }
    false
}

fn parse_node_ref(s: &str) -> Option<String> {
    if let Some(stripped) = s.strip_prefix("node://") {
        Some(stripped.to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export_xyz::{MoleculeExport, write_labels};

    fn portable_fixture_config() -> ScannerConfig {
        serde_yaml::from_str(
            r##"
spheres:
  portable:
    name: Portable
    description: Portable scanner identity test
    color: "#000000"
    priority: 1
    roots:
      - path: scan-root
        kind: repo
        recursive: true
        max_depth: 3
        ignore_patterns:
          - logs
          - workspaces
          - attachments
"##,
        )
        .expect("test config should parse")
    }

    #[test]
    fn scanned_node_identity_is_independent_of_checkout_path() {
        let first = tempfile::tempdir().expect("first checkout");
        let second = tempfile::tempdir().expect("second checkout");
        for checkout in [first.path(), second.path()] {
            let nested = checkout.join("scan-root/docs");
            std::fs::create_dir_all(&nested).expect("create fixture tree");
            std::fs::write(nested.join("evidence.md"), "portable evidence\n")
                .expect("write fixture file");
            std::fs::write(checkout.join("scan-root/.env"), "SECRET=not-for-export\n")
                .expect("write sensitive fixture");
            std::fs::write(
                checkout.join("scan-root/.env.local"),
                "SECRET=also-not-for-export\n",
            )
            .expect("write suffixed sensitive fixture");
            std::fs::write(
                checkout.join("scan-root/.Env.production"),
                "SECRET=mixed-case-not-for-export\n",
            )
            .expect("write mixed-case sensitive fixture");
            std::fs::write(
                checkout.join("scan-root/private.png"),
                b"not really an image",
            )
            .expect("write skipped-extension fixture");
            let worktree = checkout.join("scan-root/.worktrees/private-card");
            std::fs::create_dir_all(&worktree).expect("create worktree fixture");
            std::fs::write(worktree.join("private.md"), "private worktree\n")
                .expect("write worktree fixture");
            for operational_dir in [
                "logs",
                "workspaces",
                "attachments",
                "LOGS",
                "WORKSPACES",
                "ATTACHMENTS",
            ] {
                let directory = checkout.join("scan-root").join(operational_dir);
                std::fs::create_dir_all(&directory).expect("create operational fixture");
                std::fs::write(directory.join("private.md"), "private operational data\n")
                    .expect("write operational fixture");
            }

            #[cfg(unix)]
            {
                use std::os::unix::fs::symlink;

                let secret_dir = checkout.join(".env-secrets");
                std::fs::create_dir_all(&secret_dir).expect("create symlink target");
                std::fs::write(secret_dir.join("secret.md"), "symlinked secret\n")
                    .expect("write symlink target");
                symlink(&secret_dir, checkout.join("scan-root/public-alias"))
                    .expect("create directory symlink");
            }
        }

        let first_scan = Scanner::new(portable_fixture_config(), first.path())
            .scan()
            .expect("first scan");
        let second_scan = Scanner::new(portable_fixture_config(), second.path())
            .scan()
            .expect("second scan");

        assert_eq!(first_scan.nodes, second_scan.nodes);
        assert_eq!(first_scan.edges, second_scan.edges);
        let forbidden_components = [
            "/.worktrees",
            "/.env",
            "/logs",
            "/workspaces",
            "/attachments",
            "/public-alias",
            "/private.png",
        ];
        let allowed_ids: HashSet<_> = first_scan
            .nodes
            .iter()
            .map(|node| node.id.as_str())
            .collect();
        let sphere_node_id = Node::stable_id("portable", NodeKind::Sphere, "portable");
        assert!(first_scan.nodes.iter().all(|node| {
            let uri = node.uri.as_deref().unwrap_or_default().to_ascii_lowercase();
            !node.name.to_ascii_lowercase().starts_with(".env")
                && forbidden_components
                    .iter()
                    .all(|component| !uri.contains(component))
        }));
        assert!(first_scan.edges.iter().all(|edge| {
            allowed_ids.contains(edge.src_id.as_str())
                && (allowed_ids.contains(edge.dst_id.as_str()) || edge.dst_id == sphere_node_id)
        }));
        assert!(first_scan.nodes.iter().all(|node| {
            node.uri
                .as_deref()
                .is_none_or(|uri| !uri.contains(first.path().to_string_lossy().as_ref()))
                && !node.id.contains(first.path().to_string_lossy().as_ref())
        }));

        let label_path = first.path().join("public-labels.json");
        let node_count = first_scan.nodes.len();
        let export = MoleculeExport {
            nodes: first_scan.nodes,
            edges: first_scan.edges,
            spheres: first_scan.spheres,
            positions: vec![[0.0; 3]; node_count],
            atom_type_map: HashMap::new(),
            edge_pairs: Vec::new(),
        };
        write_labels(&export, &label_path).expect("write public labels");
        let public_labels = std::fs::read_to_string(label_path)
            .expect("read public labels")
            .to_ascii_lowercase();
        for forbidden in forbidden_components {
            assert!(
                !public_labels.contains(forbidden),
                "public labels contained excluded path component {forbidden}"
            );
        }
    }

    #[test]
    fn sensitive_or_operational_root_fails_closed() {
        let checkout = tempfile::tempdir().expect("checkout");
        for root in [
            ".worktrees/card",
            ".WORKTREES/card",
            ".env",
            ".env.local",
            ".ENV.production",
            "logs",
            "LOGS",
            "workspaces",
            "nested\\WORKSPACES",
            "attachments",
            "alternate/ATTACHMENTS",
        ] {
            let path = checkout.path().join(root);
            if root.to_ascii_lowercase().starts_with(".env") {
                std::fs::write(&path, "SECRET=nope\n").expect("write sensitive root");
            } else {
                std::fs::create_dir_all(&path).expect("create excluded root");
            }
            let yaml = format!(
                "spheres:\n  private:\n    name: Private\n    roots:\n      - path: {root}\n        required: true\n        recursive: true\n"
            );
            let config: ScannerConfig = serde_yaml::from_str(&yaml).expect("parse root config");
            let error = match Scanner::new(config, checkout.path()).scan() {
                Err(error) => error,
                Ok(_) => panic!("excluded configured root must fail closed: {root}"),
            };
            assert!(
                format!("{error:#}").contains("excluded scan root"),
                "{error:#}"
            );
        }
    }

    #[test]
    fn relative_root_beneath_reserved_project_ancestry_fails_closed() {
        let checkout = tempfile::tempdir().expect("checkout");
        let private_project = checkout.path().join(".worktrees/private-card");
        std::fs::create_dir_all(private_project.join("scan-root"))
            .expect("create private project fixture");

        let config: ScannerConfig = serde_yaml::from_str(
            "spheres:\n  private:\n    name: Private\n    roots:\n      - path: scan-root\n        required: true\n        recursive: true\n",
        )
        .expect("parse root config");
        let error = match Scanner::new(config, private_project).scan() {
            Err(error) => error,
            Ok(_) => panic!("root beneath reserved project ancestry must fail closed"),
        };
        assert!(
            format!("{error:#}").contains("excluded scan root"),
            "{error:#}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn configured_root_beneath_symlinked_ancestor_fails_closed() {
        use std::os::unix::fs::symlink;

        let checkout = tempfile::tempdir().expect("checkout");
        let sensitive_target = checkout.path().join(".env-secrets/subdir");
        std::fs::create_dir_all(&sensitive_target).expect("create sensitive target");
        symlink(
            checkout.path().join(".env-secrets"),
            checkout.path().join("public-alias"),
        )
        .expect("create ancestor symlink");

        let config: ScannerConfig = serde_yaml::from_str(
            "spheres:\n  private:\n    name: Private\n    roots:\n      - path: public-alias/subdir\n        required: true\n        recursive: true\n",
        )
        .expect("parse root config");
        let error = match Scanner::new(config, checkout.path()).scan() {
            Err(error) => error,
            Ok(_) => panic!("configured root beneath a symlinked ancestor must fail closed"),
        };
        assert!(
            format!("{error:#}").contains("excluded scan root"),
            "{error:#}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn relative_root_with_symlinked_project_root_fails_closed() {
        use std::os::unix::fs::symlink;

        let checkout = tempfile::tempdir().expect("checkout");
        let sensitive_project = checkout.path().join(".env-project");
        std::fs::create_dir_all(sensitive_project.join("scan-root"))
            .expect("create sensitive project target");
        let project_alias = checkout.path().join("project-alias");
        symlink(&sensitive_project, &project_alias).expect("create project-root symlink");

        let config: ScannerConfig = serde_yaml::from_str(
            "spheres:\n  private:\n    name: Private\n    roots:\n      - path: scan-root\n        required: true\n        recursive: true\n",
        )
        .expect("parse root config");
        let error = match Scanner::new(config, project_alias).scan() {
            Err(error) => error,
            Ok(_) => panic!("relative root beneath a symlinked project root must fail closed"),
        };
        assert!(
            format!("{error:#}").contains("excluded scan root"),
            "{error:#}"
        );
    }

    #[test]
    fn missing_required_root_fails_the_scan_before_persistence() {
        let config: ScannerConfig = serde_yaml::from_str(
            r##"
spheres:
        lupine-science:
          name: Lupine Science
          description: Test sphere
          color: "#000000"
          priority: 1
          roots:
          - path: definitely-not-present/pub-6-required-root
            required: true
            include: ["**/*.md"]
"##,
        )
        .expect("test config should parse");

        let error = match Scanner::new(config, env!("CARGO_MANIFEST_DIR")).scan() {
            Err(error) => error,
            Ok(_) => panic!("a missing required root must fail closed"),
        };
        let message = format!("{error:#}");
        assert!(message.contains("required scan root"), "{message}");
    }
}
