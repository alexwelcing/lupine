use lupine_wiki::{Node, NodeKind, Provenance, Sphere, Status, WikiDb, ingest_ontology};
use std::path::PathBuf;
use std::process::Command;

fn ontology_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lupine-ontology.json")
}

fn provenance_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/PROVENANCE.sha256")
}

#[test]
fn research_sphere_molecule_export_is_byte_deterministic() {
    let output = tempfile::tempdir().unwrap();
    let db_path = output.path().join("ontology.db");
    let first = output.path().join("first");
    let second = output.path().join("second");
    let mut db = WikiDb::open(&db_path).unwrap();
    ingest_ontology(&mut db, ontology_path(), provenance_path()).unwrap();
    drop(db);
    let binary = std::env::var("CARGO_BIN_EXE_lupine-wiki").unwrap();

    for destination in [&first, &second] {
        let result = Command::new(&binary)
            .args([
                "--db",
                db_path.to_str().unwrap(),
                "export-molecule",
                "--sphere",
                "lupine-research",
                "--seed",
                "42",
                "--output",
                destination.to_str().unwrap(),
                "--quiet",
            ])
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }

    for filename in [
        "sphere-grid.xyz",
        "sphere-grid.data",
        "sphere-grid.lammpstrj",
        "sphere-grid.molecule.json",
        "sphere-grid.labels.json",
    ] {
        assert_eq!(
            std::fs::read(first.join(filename)).unwrap(),
            std::fs::read(second.join(filename)).unwrap(),
            "non-deterministic export artifact: {filename}"
        );
    }
}

fn duplicate_basename_node(id: &str, uri: &str) -> Node {
    Node {
        id: id.to_string(),
        sphere_id: "portable".to_string(),
        kind: NodeKind::File,
        name: "README.md".to_string(),
        uri: Some(uri.to_string()),
        config_hash: None,
        content: None,
        status: Status::Active,
        provenance: Provenance::Scanned,
        owner_profile: None,
        updated_at: None,
    }
}

#[test]
fn molecule_export_is_independent_of_database_insertion_order() {
    let output = tempfile::tempdir().unwrap();
    let binary = std::env::var("CARGO_BIN_EXE_lupine-wiki").unwrap();
    let nodes = [
        duplicate_basename_node("node-z", "repo-z/README.md"),
        duplicate_basename_node("node-a", "repo-a/README.md"),
    ];

    for (label, insertion_order) in [("forward", [0, 1]), ("reverse", [1, 0])] {
        let db_path = output.path().join(format!("{label}.db"));
        let destination = output.path().join(label);
        let mut db = WikiDb::open(&db_path).unwrap();
        db.upsert_sphere(&Sphere {
            id: "portable".to_string(),
            name: "Portable".to_string(),
            description: "Determinism fixture".to_string(),
            color: "#000000".to_string(),
            priority: 1,
        })
        .unwrap();
        for index in insertion_order {
            db.upsert_node(&nodes[index]).unwrap();
        }
        drop(db);

        let result = Command::new(&binary)
            .args([
                "--db",
                db_path.to_str().unwrap(),
                "export-molecule",
                "--sphere",
                "portable",
                "--seed",
                "42",
                "--output",
                destination.to_str().unwrap(),
                "--quiet",
            ])
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }

    for filename in [
        "sphere-grid.xyz",
        "sphere-grid.data",
        "sphere-grid.lammpstrj",
        "sphere-grid.molecule.json",
        "sphere-grid.labels.json",
    ] {
        assert_eq!(
            std::fs::read(output.path().join("forward").join(filename)).unwrap(),
            std::fs::read(output.path().join("reverse").join(filename)).unwrap(),
            "insertion-order-dependent export artifact: {filename}"
        );
    }
}
