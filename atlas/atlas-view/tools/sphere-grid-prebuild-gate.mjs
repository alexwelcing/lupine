#!/usr/bin/env node

import { spawnSync } from 'node:child_process';
import { statSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const toolsDir = path.dirname(fileURLToPath(import.meta.url));
const verifierPath = path.join(toolsDir, 'verify-sphere-grid-gallery.mjs');

function fail(message) {
  console.error(`[sphere-grid gate] ${message}`);
  process.exit(1);
}

let verifierStat;
try {
  verifierStat = statSync(verifierPath);
} catch (error) {
  fail(`required verifier is unavailable (${verifierPath}): ${error.message}`);
}
if (!verifierStat.isFile()) {
  fail(`required verifier is not a regular file: ${verifierPath}`);
}

console.log('[sphere-grid gate] Verifying committed catalog before any rewrite...');
const result = spawnSync(process.execPath, [verifierPath], { stdio: 'inherit' });
if (result.error) {
  fail(`could not execute verifier: ${result.error.message}`);
}
if (result.signal) {
  fail(`verifier terminated by signal ${result.signal}`);
}
if (result.status !== 0) {
  fail(`verifier rejected the committed catalog (exit ${result.status ?? 'unknown'}); refusing rewrite`);
}
console.log('[sphere-grid gate] Catalog verified; rewrite may proceed.');
