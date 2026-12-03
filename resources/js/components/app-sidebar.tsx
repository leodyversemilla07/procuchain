import { NavFooter } from '@/components/nav-footer';
import { NavMain } from '@/components/nav-main';
import { NavUser } from '@/components/nav-user';
import { Sidebar, SidebarContent, SidebarFooter, SidebarHeader, SidebarMenu, SidebarMenuButton, SidebarMenuItem } from '@/components/ui/sidebar';
import { usePermissions } from '@/hooks/use-permissions';
import { type NavItem, type SharedData } from '@/types';
import { Link, usePage } from '@inertiajs/react';
import { BarChart3, Blocks, BookOpen, FileText, LayoutGrid, Mail, Network, ScrollText, Shield, ShieldAlert, Table2, Upload } from 'lucide-react';
import AppLogo from './app-logo';

const getNavItemsByRole = (role: string, permissions: ReturnType<typeof usePermissions>): NavItem[] => {
    const dashboardUrl: Record<string, string> = {
        admin: '/admin/dashboard',
        bac_secretariat: '/bac-secretariat/dashboard',
        bac_chairman: '/bac-chairman/dashboard',
        hope: '/hope/dashboard',
    };
    const procurementsUrl: Record<string, string> = {
        admin: '/admin/procurements-list',
        bac_secretariat: '/bac-secretariat/procurements-list',
        bac_chairman: '/bac-chairman/procurements-list',
        hope: '/hope/procurements-list',
    };
    const reportsUrl: Record<string, string> = {
        admin: '/admin/reports',
        bac_secretariat: '/bac-secretariat/reports',
        bac_chairman: '/bac-chairman/reports',
        hope: '/hope/reports',
    };
    const items: NavItem[] = [];

    if (permissions.hasPermission(`view ${role.replaceAll('_', '-') } dashboard`)) {
        items.push({ title: 'Dashboard', href: dashboardUrl[role], icon: LayoutGrid });
    }
    if (permissions.hasPermission('view procurement') && procurementsUrl[role]) {
        items.push({ title: 'Procurement List', href: procurementsUrl[role], icon: Table2 });
    }
    if (permissions.hasPermission('view procurement') && reportsUrl[role]) {
        items.push({ title: 'Reports', href: reportsUrl[role], icon: BarChart3 });
    }
    if (role === 'bac_secretariat' && permissions.can.manageProcurement) {
        items.push({ title: 'Procurement Initiation', href: '/bac-secretariat/procurement-initiation', icon: Upload });
    }
    if (role === 'admin') {
        items.push({ title: 'User Invitations', href: '/admin/invitations', icon: Mail });
        items.push({ title: 'User Management', href: '/admin/users', icon: Table2 });
        items.push({ title: 'Locked Accounts', href: '/admin/accounts/locked', icon: Shield });
        items.push({ title: 'Login Logs', href: '/admin/login-logs', icon: ScrollText });
        items.push({ title: 'Audit Log', href: '/admin/audit-log', icon: ScrollText });
        items.push({ title: 'Integrity Breaches', href: '/admin/integrity-breaches', icon: ShieldAlert });
        items.push({ title: 'Integrity Audit Logs', href: '/admin/integrity-audit-logs', icon: ScrollText });
        items.push({ title: 'Blockchain Explorer', href: '/admin/blockchain-explorer', icon: Blocks });
        items.push({ title: 'Blockchain Network', href: '/admin/network', icon: Network });
        items.push({ title: 'Shared Ledger', href: '/admin/shared-ledger', icon: BookOpen });
        items.push({ title: 'Workflow Config', href: '/admin/workflow-config', icon: FileText });
        items.push({ title: 'Stage Documents', href: '/admin/stage-documents', icon: FileText });
    } else if (role === 'bac_secretariat' || role === 'bac_chairman' || role === 'hope') {
        const prefix = role.replaceAll('_', '-');
        items.push({ title: 'Shared Ledger', href: `/${prefix}/shared-ledger`, icon: BookOpen });
    }

    return items;
};

const getFooterNavItemsByRole = (_role: string): NavItem[] => [];

const getRoleUrl = (role: string): string => {
    switch (role) {
        case 'bac_secretariat':
            return '/bac-secretariat/dashboard';
        case 'bac_chairman':
            return '/bac-chairman/dashboard';
        case 'hope':
            return '/hope/dashboard';
        case 'admin':
            return '/admin/dashboard';
        default:
            return '/';
    }
};

export function AppSidebar() {
    const page = usePage<SharedData>();
    const { auth } = page.props;
    const permissions = usePermissions();

    // Handle case when user is not authenticated
    if (!auth?.user) {
        return null;
    }

    // Get primary role from Spatie roles array
    const primaryRole = auth.role || auth.user.role || '';

    const mainNavItems = getNavItemsByRole(primaryRole, permissions);
    const footerNavItems = getFooterNavItemsByRole(primaryRole);

    return (
        <Sidebar collapsible="icon" variant="inset">
            <SidebarHeader>
                <SidebarMenu>
                    <SidebarMenuItem>
                        <SidebarMenuButton size="lg" render={<Link href={getRoleUrl(primaryRole)} prefetch />}>
                            <AppLogo />
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                </SidebarMenu>
            </SidebarHeader>

            <SidebarContent>
                <NavMain items={mainNavItems} />
            </SidebarContent>

            <SidebarFooter>
                <NavFooter items={footerNavItems} className="mt-auto" />
                <NavUser />
            </SidebarFooter>
        </Sidebar>
    );
}
