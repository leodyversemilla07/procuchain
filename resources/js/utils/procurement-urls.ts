const ROLE_PREFIXES: Record<string, string> = {
    admin: '/admin',
    bac_chairman: '/bac-chairman',
    bac_secretariat: '/bac-secretariat',
    hope: '/hope',
};

const rolePrefix = (role?: string | null): string => (role ? (ROLE_PREFIXES[role] ?? '') : '');

export const procurementListUrl = (role?: string | null): string => `${rolePrefix(role)}/procurements-list`;

export const procurementShowUrl = (role: string | null | undefined, prNumber: string): string =>
    `${procurementListUrl(role)}/${encodeURIComponent(prNumber)}`;

export const procurementArchiveUrl = (prNumber: string): string =>
    `/bac-secretariat/procurement/${encodeURIComponent(prNumber)}/archive`;

export const procurementVerificationUrl = (prNumber: string): string =>
    `/procurement/${encodeURIComponent(prNumber)}/verification`;

export const procurementInitiationUrl = (): string => '/bac-secretariat/procurement-initiation';
