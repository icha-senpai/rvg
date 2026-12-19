import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig, type ProxyOptions } from 'vite';

const proxy: Record<string, ProxyOptions> = {
	'^/auth/token$': { target: 'http://127.0.0.1:3102', changeOrigin: false }
};

// The HTTPS staging page cannot rely on a browser granting loopback access.
// Expose only the two SDK routes needed for Horizon sign-in, not the database API.
const stagingDatabase = process.env.HORIZON_STAGING_SPACETIME_PROXY;
const stagingSite =
	process.env.HORIZON_STAGING_BUILD === '1' ? '../../.runtime/staging-site' : undefined;
if (stagingDatabase) {
	if (!/^http:\/\/127\.0\.0\.1:[1-9]\d{0,4}$/.test(stagingDatabase)) {
		throw new Error('HORIZON_STAGING_SPACETIME_PROXY must be a loopback HTTP origin.');
	}
	proxy['^/v1/identity/websocket-token$'] = { target: stagingDatabase };
	proxy['^/v1/database/horizon-2-owned/subscribe(?:\\?|$)'] = {
		target: stagingDatabase,
		ws: true
	};
}

export default defineConfig({
	server: {
		allowedHosts: ['horizon.test'],
		proxy
	},
	plugins: [
		sveltekit({
			compilerOptions: {
				// Force runes mode for the project, except for libraries. Can be removed in svelte 6.
				runes: ({ filename }) =>
					filename.split(/[/\\]/).includes('node_modules') ? undefined : true
			},
			adapter: adapter({ fallback: 'index.html', pages: stagingSite, assets: stagingSite })
		})
	]
});
