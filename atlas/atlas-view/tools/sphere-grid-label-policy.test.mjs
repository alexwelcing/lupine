import assert from 'node:assert/strict';
import test from 'node:test';

import { assertPublicLabels, privatePathReason } from './sphere-grid-label-policy.mjs';
import { assertPortableLabels as assertGeneratorLabels } from './generate-sphere-grid-gallery.mjs';
import { assertPortableLabels as assertVerifierLabels } from './verify-sphere-grid-gallery.mjs';

const hermesHome = '~/' + '.hermes';

const rejectedPaths = [
  '.env',
  '.env.local',
  '.Env.production',
  'repo/.worktrees/private-card/evidence.md',
  'repo/.WORKTREES/private-card/evidence.md',
  'logs/worker.log',
  'custom/Hermes/WORKSPACES/t_private/result.json',
  'alternate\\attachments\\t_private\\secret.txt',
  `${hermesHome}/kanban/boards/lupine/logs/worker.log`,
  `node-hermes://file/${hermesHome}/kanban/boards/lupine/attachments/t_private/secret.txt`,
  '/home/alex/private/file.md',
  'node-sphere://file//home/alex/private/file.md',
  'C:\\Users\\alex\\private\\file.md',
];

test('generator and verifier policy rejects sensitive and operational paths', () => {
  for (const value of rejectedPaths) {
    assert.ok(privatePathReason(value), `expected rejection for ${value}`);
    const labels = [{ text: 'otherwise harmless', description: value }];
    assert.throws(() => assertPublicLabels(labels), /refusing/);
    assert.throws(() => assertGeneratorLabels(labels), /refusing/);
    assert.throws(() => assertVerifierLabels(labels), /refusing/);
  }
});

test('policy checks every public string field', () => {
  assert.throws(
    () => assertPublicLabels([{ text: '.env.production', detail: 'file · hermes-core' }]),
    /label text/,
  );
  assert.throws(
    () => assertPublicLabels([{ text: 'safe', future_path_field: 'repo/.worktrees/card' }]),
    /label future_path_field/,
  );
  assert.throws(
    () =>
      assertPublicLabels([
        { text: 'safe', metadata: { source: 'alternate/attachments/private-card/result.json' } },
      ]),
    /label metadata\.source/,
  );
});

test('policy allows portable public labels without reserved components', () => {
  assert.doesNotThrow(() =>
    assertPublicLabels([
      {
        description: '../lupine-rhizo/contracts/evidence.json',
        id: 'node-lupine-science://file/../lupine-rhizo/contracts/evidence.json',
        text: 'evidence.json',
      },
    ]),
  );
});