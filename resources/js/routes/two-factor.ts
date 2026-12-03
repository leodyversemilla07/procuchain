type FormAction = () => { url: string; method: 'post' | 'delete' };

export const enable: FormAction = () => ({ url: '/user/two-factor-authentication', method: 'post' });
export const disable: FormAction = () => ({ url: '/user/two-factor-authentication', method: 'delete' });
export const confirm: FormAction = () => ({ url: '/user/confirmed-two-factor-authentication', method: 'post' });
export const regenerateRecoveryCodes: FormAction = () => ({ url: '/user/two-factor-recovery-codes', method: 'post' });
export const qrCode = { url: () => '/user/two-factor-qr-code' };
export const secretKey = { url: () => '/user/two-factor-secret-key' };
export const recoveryCodes = { url: () => '/user/two-factor-recovery-codes' };
