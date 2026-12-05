import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { access, copyFile, mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const TOOLS = path.dirname(fileURLToPath(import.meta.url));

function sha256(bytes) {
  return createHash('sha256').update(bytes).digest('hex');
}

async function writeFixture(root) {
  const output = path.join(root, 'apps/web/public/generated/lupine-wiki');
  await mkdir(output, { recursive: true });

  const artifacts = {
    xyz: ['sphere-grid.xyz', '1\nfixture\n'],
    data: ['sphere-grid.data', '1 atoms\n0 bonds\n'],
    lammpstrj: [
      'sphere-grid.lammpstrj',
      'ITEM: TIMESTEP\n0\nITEM: NUMBER OF ATOMS\n1\n',
    ],
    molecule: [
      'sphere-grid.molecule.json',
      `${JSON.stringify({ node_count: 1, edge_count: 0, spheres: [] })}\n`,
    ],
    labels: [
      'sphere-grid.labels.json',
      `${JSON.stringify({
        labels: [
          {
            atom_id: 1,
            sphere_id: 'lupine-science',
            node_kind: 'repo',
            text: 'lupine-rhizo',
            path: 'lupine-rhizo',
          },
        ],
      })}\n`,
    ],
  };

  const catalogArtifacts = {};
  for (const [name, [filename, content]] of Object.entries(artifacts)) {
    const bytes = Buffer.from(content);
    await writeFile(path.join(output, filename), bytes);
    catalogArtifacts[name] = { path: filename, bytes: bytes.length, sha256: sha256(bytes) };
  }

  const catalog = {
    schema: 'lupine.sphere-grid-gallery.v1',
    graph: { spheres: 0, nodes: 1, edges: 0, labels: 1 },
    required_sources: [{ sphere: 'lupine-science', kind: 'repo', root: 'lupine-rhizo' }],
    artifacts: catalogArtifacts,
  };
  await writeFile(path.join(output, 'catalog.json'), `${JSON.stringify(catalog, null, 2)}\n`);
  return path.join(output, 'catalog.json');
}

async function makeBuildFixture() {
  const root = await mkdtemp(path.join(os.tmpdir(), 'sphere-grid-gate-'));
  const tools = path.join(root, 'tools');
  await mkdir(tools, { recursive: true });
  const requiredTools = ['sphere-grid-prebuild-gate.mjs', 'verify-sphere-grid-gallery.mjs'];
  const optionalPolicy = 'sphere-grid-label-policy.mjs';
  try {
    await access(path.join(TOOLS, optionalPolicy));
    requiredTools.push(optionalPolicy);
  } catch {
    // The verifier only needs this helper on branches with label-policy hardening.
  }
  for (const filename of requiredTools) {
    await copyFile(path.join(TOOLS, filename), path.join(tools, filename));
  }
  const catalogPath = await writeFixture(root);
  await writeFile(
    path.join(root, 'package.json'),
    `${JSON.stringify({
      private: true,
      scripts: {
        build:
          "node tools/sphere-grid-prebuild-gate.mjs && node -e \"require('node:fs').writeFileSync('build-ran', 'yes')\"",
      },
    })}\n`,
  );
  return { root, catalogPath };
}

test('build stops at the gate when catalog.json drifts', async () => {
  const { root, catalogPath } = await makeBuildFixture();
  try {
    const catalog = JSON.parse(await readFile(catalogPath, 'utf8'));
    catalog.graph.nodes += 1;
    await writeFile(catalogPath, `${JSON.stringify(catalog, null, 2)}\n`);

    const result = spawnSync('npm', ['run', 'build'], { cwd: root, encoding: 'utf8' });

    assert.notEqual(result.status, 0, 'the build must fail before rewriting drifted assets');
    assert.match(`${result.stdout}\n${result.stderr}`, /catalog\/meta node count mismatch/);
    await assert.rejects(readFile(path.join(root, 'build-ran')), { code: 'ENOENT' });
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test('all local and CI catalog rewrite entry points run the gate first', async () => {
  const atlasRoot = path.resolve(TOOLS, '..');
  const rootPackage = JSON.parse(await readFile(path.join(atlasRoot, 'package.json'), 'utf8'));
  const webPackage = JSON.parse(await readFile(path.join(atlasRoot, 'apps/web/package.json'), 'utf8'));
  const workflow = await readFile(path.resolve(atlasRoot, '../../.github/workflows/atlas-view-ci.yml'), 'utf8');
  const generator = await readFile(path.join(TOOLS, 'generate-sphere-grid-gallery.mjs'), 'utf8');

  assert.match(generator, /runSphereGridPrebuildGate\(\)/, 'direct generator execution must not bypass the gate');

  for (const scriptName of ['generate:sphere-grid', 'generate:sphere-grid:assets']) {
    const script = rootPackage.scripts[scriptName];
    assert.match(script, /sphere-grid-prebuild-gate\.mjs/);
    assert.ok(
      script.indexOf('sphere-grid-prebuild-gate.mjs') < script.indexOf('generate-sphere-grid-gallery.mjs'),
      `${scriptName} must run the drift gate before the generator`,
    );
  }

  const webBuild = webPackage.scripts.build;
  assert.match(webBuild, /sphere-grid-prebuild-gate\.mjs/);
  assert.ok(
    webBuild.indexOf('sphere-grid-prebuild-gate.mjs') < webBuild.indexOf('generate-sphere-grid-gallery.mjs'),
    'the atlas web build must gate its catalog rewrite',
  );

  const ciGate = workflow.indexOf('node tools/sphere-grid-prebuild-gate.mjs');
  const ciBuild = workflow.indexOf('run: pnpm build');
  assert.notEqual(ciGate, -1, 'CI must invoke the sphere-grid gate explicitly');
  assert.ok(ciGate < ciBuild, 'CI must run the sphere-grid gate before the build');
});
