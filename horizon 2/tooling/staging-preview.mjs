import { access, lstat } from 'node:fs/promises';
import { createServer } from 'node:net';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createBuilder, loadConfigFromFile, preview } from 'vite';

const root = fileURLToPath(new URL('../', import.meta.url));
const web = join(root, 'apps', 'web');
const runtime = join(root, '.runtime');
const outDir = join(runtime, 'staging-site');
const host = '127.0.0.1';
const port = 5273;

// Do not replace files beneath a running staging preview.
const listener = createServer();
await new Promise((resolve, reject) => {
  listener.once('error', reject);
  listener.listen(port, host, () => listener.close(resolve));
});
for (const path of [runtime, outDir]) {
  const info = await lstat(path).catch(error => {
    if (error.code !== 'ENOENT') throw error;
  });
  if (info && !info.isDirectory()) throw new Error(`Unsafe staging path: ${path}`);
}

process.chdir(web);
process.env.HORIZON_STAGING_BUILD = '1';
process.env.HORIZON_STAGING_SPACETIME_PROXY = 'http://127.0.0.1:3100';
process.env.PUBLIC_SPACETIME_URI = 'wss://horizon.ichaa.dev';
process.env.PUBLIC_SPACETIME_DATABASE = 'horizon-2-owned';
const builder = await createBuilder({ root: web });
await builder.buildApp();
await access(join(outDir, 'index.html'));

// SvelteKit's preview serves its mutable intermediate output. Serve only the
// staged static output so a normal local build can't break the public preview.
const config = await loadConfigFromFile(
  { command: 'serve', mode: 'production', isPreview: true },
  join(web, 'vite.config.ts'),
);
if (!config?.config.server?.proxy) throw new Error('Horizon staging proxy is missing');
const server = await preview({
  root: web,
  configFile: false,
  build: { outDir },
  preview: {
    host,
    port,
    strictPort: true,
    allowedHosts: ['horizon.ichaa.dev', 'horizon.test'],
    proxy: config.config.server.proxy,
  },
});
server.printUrls();
