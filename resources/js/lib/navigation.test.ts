import { getFooterNavItemsByRole, getNavItemsByRole, getRoleUrl, type NavigationPermissions } from '@/lib/navigation';
import { describe, expect, it } from 'vitest';

const noCapabilities: NavigationPermissions['can'] = {
    manageProcurement: false,
    approveProcurement: false,
    manageDocuments: false,
    viewDocuments: false,
    manageStages: false,
    accessBlockchain: false,
    manageUsers: false,
};

function permissionsFor(role: string, granted: string[] = []): NavigationPermissions {
    return {
        hasPermission: (permission) => {
            const names = Array.isArray(permission) ? permission : [permission];
            return names.some((name) => granted.includes(name));
        },
        can: { ...noCapabilities },
    };
}

const titles = (role: string, granted: string[]): string[] =>
    getNavItemsByRole(role, permissionsFor(role, granted)).map((item) => item.title);

describe('sidebar navigation', () => {
    it('shows the admin tools', () => {
        expect(titles('admin', ['view admin dashboard', 'view procurement'])).toEqual([
            'Dashboard',
            'Procurement List',
            'Reports',
            'User Invitations',
            'User Management',
            'Locked Accounts',
            'Login Logs',
            'Audit Log',
            'Integrity Breaches',
            'Integrity Audit Logs',
            'Blockchain Explorer',
            'Blockchain Network',
            'Shared Ledger',
            'Workflow Config',
            'Stage Documents',
        ]);
    });

    it('shows the BAC Secretariat tools', () => {
        const permissions = permissionsFor('bac_secretariat', [
            'view bac-secretariat dashboard',
            'view procurement',
        ]);
        permissions.can.manageProcurement = true;

        expect(
            getNavItemsByRole('bac_secretariat', permissions).map((item) => ({
                title: item.title,
                href: item.href,
            })),
        ).toEqual([
            { title: 'Dashboard', href: '/bac-secretariat/dashboard' },
            { title: 'Procurement List', href: '/bac-secretariat/procurements-list' },
            { title: 'Reports', href: '/bac-secretariat/reports' },
            { title: 'Procurement Initiation', href: '/bac-secretariat/procurement-initiation' },
            { title: 'Shared Ledger', href: '/bac-secretariat/shared-ledger' },
        ]);
    });

    it('shows the BAC Chairman tools', () => {
        expect(titles('bac_chairman', ['view bac-chairman dashboard', 'view procurement'])).toEqual([
            'Dashboard',
            'Procurement List',
            'Reports',
            'Shared Ledger',
        ]);
    });

    it('shows the HOPE tools', () => {
        expect(titles('hope', ['view hope dashboard', 'view procurement'])).toEqual([
            'Dashboard',
            'Procurement List',
            'Reports',
            'Shared Ledger',
        ]);
    });

    it('hides the items whose permission is missing', () => {
        expect(titles('bac_chairman', [])).toEqual(['Shared Ledger']);
        expect(titles('admin', [])).toEqual([
            'User Invitations',
            'User Management',
            'Locked Accounts',
            'Login Logs',
            'Audit Log',
            'Integrity Breaches',
            'Integrity Audit Logs',
            'Blockchain Explorer',
            'Blockchain Network',
            'Shared Ledger',
            'Workflow Config',
            'Stage Documents',
        ]);
    });

    it('has no footer items', () => {
        expect(getFooterNavItemsByRole('admin')).toEqual([]);
    });

    it('links every role to its dashboard', () => {
        expect(getRoleUrl('admin')).toBe('/admin/dashboard');
        expect(getRoleUrl('bac_secretariat')).toBe('/bac-secretariat/dashboard');
        expect(getRoleUrl('bac_chairman')).toBe('/bac-chairman/dashboard');
        expect(getRoleUrl('hope')).toBe('/hope/dashboard');
        expect(getRoleUrl('guest')).toBe('/');
    });
});
