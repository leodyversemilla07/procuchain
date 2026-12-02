const users = {
    index: { url: () => '/admin/users' },
    store: { url: () => '/admin/users' },
    update: { url: ({ user }: { user: number }) => `/admin/users/${user}` },
    destroy: { url: ({ user }: { user: number }) => `/admin/users/${user}` },
    bulkDelete: { url: () => '/admin/users' },
    resetPassword: { url: (user: number) => `/admin/users/${user}/reset-password` },
};

export default users;
export const index = users.index;
