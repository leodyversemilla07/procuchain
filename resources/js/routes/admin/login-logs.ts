const loginLogs = {
    index: { url: () => '/admin/login-logs' },
    recent: {
        url: ({ query }: { query?: { limit?: number } } = {}) => {
            const limit = query?.limit;
            return limit ? `/admin/login-logs/recent?limit=${limit}` : '/admin/login-logs/recent';
        },
    },
    statistics: { url: () => '/admin/login-logs/statistics' },
    suspicious: { url: () => '/admin/login-logs/suspicious' },
    blockIp: { url: () => '/admin/login-logs/block-ip' },
    unblockIp: { url: () => '/admin/login-logs/unblock-ip' },
    blockedIps: { url: () => '/admin/login-logs/blocked-ips' },
};

export default loginLogs;
export const index = loginLogs.index;
export const recent = loginLogs.recent;
export const statistics = loginLogs.statistics;
export const suspicious = loginLogs.suspicious;
export const blockIp = loginLogs.blockIp;
export const unblockIp = loginLogs.unblockIp;
export const blockedIps = loginLogs.blockedIps;
