/** Prepare a Tauri v2 static updater manifest for a reviewed signed candidate.
 * This is a packaging check, not a cryptographic verification of the installer.
 * The Tauri updater must verify the signature against the pinned public key.
 */
import { readFile, readdir, stat, writeFile } from 'node:fs/promises';
import { join, basename } from 'node:path';
import { pathToFileURL } from 'node:url';

const REPO = 'Aventas-Org/Aventas-Companion';
export function stableVersion(value) {
  if (typeof value !== 'string' || !/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(value))
    throw new Error('Expected a stable numeric version (major.minor.patch).');
  const [major, minor, patch] = value.split('.').map(Number);
  if (major > 255 || minor > 255 || patch > 65535)
    throw new Error('Version exceeds Windows installer limits.');
  return value;
}
export function buildManifest({ version, filename, signature }) {
  stableVersion(version);
  if (
    typeof filename !== 'string' ||
    !/^[A-Za-z0-9][A-Za-z0-9._-]*\.exe$/.test(filename) ||
    filename.includes('..')
  )
    throw new Error('Expected a safe Windows NSIS installer asset filename.');
  if (
    typeof signature !== 'string' ||
    signature.length > 8192 ||
    !/^[A-Za-z0-9+/]+={0,2}$/.test(signature) ||
    signature.length % 4 !== 0 ||
    !Buffer.from(signature, 'base64').toString('utf8').startsWith('untrusted comment:')
  )
    throw new Error('Missing or malformed Tauri signature.');
  return {
    version,
    notes: 'Aventas Companion signed update candidate.',
    platforms: {
      'windows-x86_64': {
        signature,
        url:
          'https://github.com/' +
          REPO +
          '/releases/download/signed-v' +
          version +
          '/' +
          encodeURIComponent(filename),
      },
    },
  };
}
export async function packageCandidate(source, destination, version) {
  stableVersion(version);
  const installers = (await readdir(source)).filter((name) => name.endsWith('.exe'));
  if (installers.length !== 1) throw new Error('Expected exactly one NSIS installer.');
  const original = installers[0],
    file = original.replace(/ /g, '-');
  const binary = join(source, original),
    sigFile = binary + '.sig';
  if (!(await stat(binary)).size) throw new Error('Installer is empty.');
  const signature = (await readFile(sigFile, 'utf8')).trim();
  const manifest = buildManifest({ version, filename: file, signature });
  // Exclusive writes avoid silently replacing a candidate with different bytes.
  await writeFile(join(destination, file), await readFile(binary), { flag: 'wx' });
  await writeFile(join(destination, file + '.sig'), signature + '\n', { flag: 'wx' });
  await writeFile(join(destination, 'latest.json'), JSON.stringify(manifest, null, 2) + '\n', {
    flag: 'wx',
  });
  return { version, installer: basename(file), manifest: 'latest.json' };
}
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [, , source, destination, version] = process.argv;
  packageCandidate(source, destination, version)
    .then((result) => console.log(JSON.stringify(result)))
    .catch((error) => {
      console.error(error.message);
      process.exitCode = 1;
    });
}
