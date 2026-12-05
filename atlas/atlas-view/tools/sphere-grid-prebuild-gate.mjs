#!/usr/bin/env node

import { spawnSync } from 'node:child_process';
import { statSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const toolsDir = path.dirname(fileURLToPath(import.meta.url));
const verifierPath = path.join(toolsDir, 'verify-sphere-grid-gallery.mjs');

export function runSphereGridPrebuildGate() {
  let verifierStat;
  try {
    verifierStat = statSync(verifierPath);
  } catch (error) {
    throw new Error(`required verifier is unavailable (${verifierPath}): ${error.message}`);
  }
  if (!verifierStat.isFile()) {
    throw new Error(`required verifier is not a regular file: ${verifierPath}`);
  }

  console.log('[sphere-grid gate] Verifying committed catalog before any rewrite...');
  const result = spawnSync(process.execPath, [verifierPath], { stdio: 'inherit' });
  if (result.error) {
    throw new Error(`could not execute verifier: ${result.error.message}`);
  }
  if (result.signal) {
    throw new Error(`verifier terminated by signal ${result.signal}`);
  }
  if (result.status !== 0) {
    throw new Error(
      `verifier rejected the committed catalog (exit ${result.status ?? 'unknown'}); refusing rewrite`,
    );
  }
  console.log('[sphere-grid gate] Catalog verified; rewrite may proceed.');
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    runSphereGridPrebuildGate();
  } catch (error) {
    console.error(`[sphere-grid gate] ${error.message}`);
    process.exit(1);
  }
}
