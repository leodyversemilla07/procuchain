import { spawnSync } from 'node:child_process';
import { existsSync, rmSync } from 'node:fs';
import { join } from 'node:path';

import { E2E_DATABASE_FILES, E2E_ENV, projectRoot } from './support/environment';

export default async function globalSetup() {
    const manifest = join(projectRoot, 'public', 'build', 'manifest.json');
    if (!existsSync(manifest)) {
        throw new Error('Built frontend assets are missing. Run `npm run test:e2e` or `npm run build` first.');
    }

    if (existsSync(join(projectRoot, 'public', 'hot'))) {
        throw new Error('`public/hot` exists. Stop the Vite dev server so E2E runs against the built frontend.');
    }

    for (const file of E2E_DATABASE_FILES) {
        rmSync(join(projectRoot, file), { force: true });
    }

    const result = spawnSync('cargo', ['run', '--quiet', '--', 'migrate', '--seed', '--no-interaction'], {
        cwd: projectRoot,
        env: { ...process.env, ...E2E_ENV },
        stdio: 'inherit',
    });

    if (result.error) {
        throw result.error;
    }

    if (result.status !== 0) {
        throw new Error(`E2E database migration failed with exit code ${result.status}.`);
    }
}
