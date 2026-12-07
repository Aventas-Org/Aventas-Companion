import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtemp, mkdir, writeFile, readFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import {
  stableVersion,
  buildManifest,
  packageCandidate,
} from '../scripts/signed-update-manifest.mjs';

// A shape-only fixture, deliberately NOT a real cryptographic signature.
const signature = Buffer.from('untrusted comment: test fixture\nnot-a-real-signature').toString(
  'base64',
);
test('stable Windows version and fixed repository URL', () => {
  const result = buildManifest({ version: '1.2.3', filename: 'Aventas-setup.exe', signature });
  assert.equal(
    result.platforms['windows-x86_64'].url,
    'https://github.com/Aventas-Org/Aventas-Companion/releases/download/signed-v1.2.3/Aventas-setup.exe',
  );
  assert.equal(result.platforms['windows-x86_64'].signature, signature);
});
test('rejects previews, unsafe versions, paths and empty signatures', () => {
  for (const version of ['1.2.3-preview', '01.2.3', '1.2.65536', '256.1.0', '1.2', '1.2.3+foo'])
    assert.throws(() => stableVersion(version));
  for (const filename of [
    '../setup.exe',
    'https://evil.test/x.exe',
    'a/b.exe',
    'x.msi',
    'setup..exe',
  ])
    assert.throws(() => buildManifest({ version: '1.2.3', filename, signature }));
  for (const invalid of ['', 'abcd', 'not valid', null])
    assert.throws(() =>
      buildManifest({ version: '1.2.3', filename: 'setup.exe', signature: invalid }),
    );
});
test('requires paired signature and does not overwrite existing candidate', async () => {
  const root = await mkdtemp(join(tmpdir(), 'aventas-updater-'));
  try {
    const source = join(root, 'source'),
      dest = join(root, 'dest');
    await mkdir(source);
    await mkdir(dest);
    await writeFile(join(source, 'Aventas Setup.exe'), 'test installer');
    await assert.rejects(() => packageCandidate(source, dest, '1.2.3'));
    await writeFile(join(source, 'Aventas Setup.exe.sig'), signature);
    await packageCandidate(source, dest, '1.2.3');
    assert.equal(await readFile(join(dest, 'Aventas-Setup.exe'), 'utf8'), 'test installer');
    const manifest = JSON.parse(await readFile(join(dest, 'latest.json'), 'utf8'));
    assert.equal(manifest.version, '1.2.3');
    await assert.rejects(() => packageCandidate(source, dest, '1.2.3'));
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
