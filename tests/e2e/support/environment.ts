import { fileURLToPath } from 'node:url';
import { resolve } from 'node:path';

export const projectRoot = resolve(fileURLToPath(new URL('../../..', import.meta.url)));

export const E2E_PORT = Number(process.env.E2E_PORT ?? 8765);
export const E2E_BASE_URL = `http://127.0.0.1:${E2E_PORT}`;

export const E2E_RPC_PORT = Number(process.env.E2E_RPC_PORT ?? 4876);
export const E2E_RPC_URL = `http://127.0.0.1:${E2E_RPC_PORT}`;

export const E2E_DATABASE_FILE = 'procuchain.e2e.sqlite';
export const E2E_DATABASE_FILES = [E2E_DATABASE_FILE, `${E2E_DATABASE_FILE}-wal`, `${E2E_DATABASE_FILE}-shm`];

export const E2E_APP_KEY = 'base64:cHJvY3VjaGFpbi1lMmUtdGVzdC1rZXktMzItYnl0ZSE=';

export const E2E_ENV: Record<string, string> = {
    APP_NAME: 'ProcuChain',
    APP_ENV: 'local',
    APP_DEBUG: 'true',
    APP_KEY: E2E_APP_KEY,
    APP_URL: E2E_BASE_URL,
    SERVER_HOST: '127.0.0.1',
    SERVER_PORT: String(E2E_PORT),
    DB_CONNECTION: 'sqlite',
    DATABASE_URL: `sqlite://${E2E_DATABASE_FILE}?mode=rwc`,
    BCRYPT_ROUNDS: '4',
    SESSION_DRIVER: 'database',
    CACHE_STORE: 'database',
    QUEUE_CONNECTION: 'sync',
    MAIL_MAILER: 'log',
    BROADCAST_CONNECTION: 'log',
    FEATURE_STORE: 'memory',
    WORKFLOW_STORE: 'memory',
    MULTICHAIN_AUDIT_STREAMS_ENABLED: 'false',
    MULTICHAIN_RPC_HOST: '127.0.0.1',
    MULTICHAIN_RPC_PORT: String(E2E_RPC_PORT),
    MULTICHAIN_RPC_PASSWORD: 'test-rpc-password',
    INERTIA_SSR: 'false',
    OTEL_SDK_DISABLED: 'true',
    SENTRY_DSN: '',
    VAPID_PUBLIC_KEY: 'test-public-key',
    SMS_SENDER: 'log',
    LOG_CHANNEL: 'stderr',
    LOG_LEVEL: 'info',
};
