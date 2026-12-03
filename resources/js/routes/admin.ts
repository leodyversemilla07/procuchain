import loginLogs from './admin/login-logs';

type Route = { url: () => string };

export const dashboard: Route = { url: () => '/admin/dashboard' };

const users = {
    index: { url: () => '/admin/users' },
    store: { url: () => '/admin/users' },
    update: { url: ({ user }: { user: number }) => `/admin/users/${user}` },
    destroy: { url: ({ user }: { user: number }) => `/admin/users/${user}` },
    bulkDelete: { url: () => '/admin/users' },
    resetPassword: { url: (user: number) => `/admin/users/${user}/reset-password` },
};

export { loginLogs };

export default { dashboard, users, loginLogs };
