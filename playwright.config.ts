import { defineConfig, devices } from '@playwright/test';

import { E2E_BASE_URL, E2E_ENV, E2E_PORT, E2E_RPC_PORT, E2E_RPC_URL } from './tests/e2e/support/environment';

export default defineConfig({
    testDir: './tests/e2e',
    testMatch: '**/*.e2e.ts',
    fullyParallel: false,
    workers: 1,
    forbidOnly: Boolean(process.env.CI),
    retries: 0,
    reporter: process.env.CI ? [['github'], ['list']] : 'list',
    timeout: 60_000,
    expect: {
        timeout: 10_000,
    },
    globalSetup: './tests/e2e/global-setup.ts',
    use: {
        baseURL: E2E_BASE_URL,
        trace: 'retain-on-failure',
        screenshot: 'only-on-failure',
        video: 'retain-on-failure',
    },
    projects: [
        {
            name: 'chromium',
            use: { ...devices['Desktop Chrome'] },
        },
    ],
    webServer: [
        {
            command: 'node tests/e2e/support/fake-multichain-rpc.mjs',
            url: `${E2E_RPC_URL}/health`,
            env: { E2E_RPC_PORT: String(E2E_RPC_PORT) },
            reuseExistingServer: false,
            timeout: 30_000,
            stdout: 'ignore',
            stderr: 'pipe',
        },
        {
            command: `cargo run --quiet -- serve --host 127.0.0.1 --port ${E2E_PORT}`,
            url: `${E2E_BASE_URL}/up`,
            env: E2E_ENV,
            reuseExistingServer: false,
            timeout: 120_000,
            stdout: 'ignore',
            stderr: 'pipe',
        },
    ],
});
