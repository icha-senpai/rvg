import { execFileSync } from 'node:child_process';
import { cpSync, mkdirSync } from 'node:fs';
import { resolve } from 'node:path';

const app = import.meta.dirname;
const workspace = resolve(app, '../..');
const target = resolve(workspace, 'target');
const output = resolve(app, 'build');
const run = (program, args) => execFileSync(program, args, { cwd: workspace, stdio: 'inherit' });

run('cargo', [
  'build', '--locked', '--release', '--package', 'horizon-portal-preview',
  '--target', 'wasm32-unknown-unknown', '--target-dir', target,
]);

mkdirSync(output, { recursive: true });
run(process.env.WASM_BINDGEN || 'wasm-bindgen', [
  resolve(target, 'wasm32-unknown-unknown/release/horizon_portal_preview.wasm'),
  '--target', 'web', '--out-dir', output, '--out-name', 'portal', '--no-typescript',
]);
for (const file of ['index.html', 'portal.css', 'operations.css', 'art']) {
  cpSync(resolve(app, 'static', file), resolve(output, file), { recursive: true });
}
