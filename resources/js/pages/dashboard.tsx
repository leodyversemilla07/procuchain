import { AdminActivityAnalytics, type UserActivityAnalytics } from '@/components/dashboard/admin-activity-analytics';
import { ModeDistributionCard, type ModeStatistics } from '@/components/dashboard/mode-distribution-card';
import { PriorityActionsStack } from '@/components/dashboard/priority-actions-stack';
import { ProcurementDistributionCard } from '@/components/dashboard/procurement-distribution-card';
import { RecentActivitiesList, type RecentActivityItem } from '@/components/dashboard/recent-activities-list';
import { RecentProcurementsTable, type RecentProcurementItem } from '@/components/dashboard/recent-procurements-table';
import { StageDistributionCard } from '@/components/dashboard/stage-distribution-card';
import { HeroCard } from '@/components/hero-card';
import { StatsGrid } from '@/components/stats-grid';
import { Card, CardContent } from '@/components/ui/card';
import AppLayout from '@/layouts/app-layout';
import { buildErrorState, deduplicateProcurements, formatStageName, formatUserName } from '@/utils/dashboard';
import { Deferred, Head, Link, usePage } from '@inertiajs/react';
import type { PageProps } from '@inertiajs/core';
import { Activity, Bell, CheckCircle, FileIcon, FileText, Users } from 'lucide-react';
import { useMemo } from 'react';

interface DashboardStats {
    ongoingProjects: number;
    pendingActions: number;
    completedBiddings: number;
    totalDocuments: number;
}

interface DashboardProps extends PageProps {
    auth: { role?: string | null; user?: { role?: string | null; name?: string } };
    stats: DashboardStats;
    recentProcurements: RecentProcurementItem[];
    procurementDistribution: RecentProcurementItem[];
    recentActivities: RecentActivityItem[];
    priorityActions: { id: string; title: string; action: string; route: string }[];
    modeStatistics: ModeStatistics;
    analytics?: { user_activity?: UserActivityAnalytics };
    error?: string;
}

const roleContent: Record<string, { title: string; description: string }> = {
    admin: { title: 'Admin Dashboard', description: 'Overview of procurement activity and system operations.' },
    bac_secretariat: {
        title: 'BAC Secretariat Dashboard',
        description: 'Overview of procurement activities and pending tasks.',
    },
    bac_chairman: {
        title: 'BAC Chairman Dashboard',
        description: 'Overview of procurement activities and committee work.',
    },
    hope: { title: 'HOPE Dashboard', description: 'High-level overview of procurement status and activity.' },
};

export default function Dashboard() {
    const {
        auth,
        stats,
        recentProcurements,
        procurementDistribution,
        recentActivities,
        priorityActions,
        modeStatistics,
        analytics,
        error,
    } = usePage<DashboardProps>().props;
    const role = auth.role ?? auth.user?.role ?? '';
    const content = roleContent[role] ?? { title: 'Dashboard', description: 'Overview of procurement activity.' };
    const dashboardUrl =
        role === 'admin'
            ? '/admin/dashboard'
            : role === 'bac_secretariat'
              ? '/bac-secretariat/dashboard'
              : role === 'bac_chairman'
                ? '/bac-chairman/dashboard'
                : role === 'hope'
                  ? '/hope/dashboard'
                  : '/dashboard';
    const procurementListUrl =
        role === 'admin'
            ? '/admin/procurements-list'
            : role === 'bac_chairman'
              ? '/bac-chairman/procurements-list'
              : role === 'hope'
                ? '/hope/procurements-list'
                : '/bac-secretariat/procurements-list';
    const stageDistribution = useMemo(() => {
        return procurementDistribution.reduce<Record<string, number>>((distribution, procurement) => {
            const stage = formatStageName(procurement.stage);
            distribution[stage] = (distribution[stage] ?? 0) + 1;
            return distribution;
        }, {});
    }, [procurementDistribution]);
    const recentProcurementItems = useMemo(() => deduplicateProcurements(recentProcurements), [recentProcurements]);
    const statsItems = [
        {
            id: 'ongoing-projects',
            label: 'Ongoing Projects',
            value: stats?.ongoingProjects ?? 0,
            icon: FileText,
            iconClassName: 'text-primary bg-primary/10',
        },
        ...(role === 'bac_secretariat'
            ? [
                  {
                      id: 'pending-actions',
                      label: 'Pending Actions',
                      value: stats?.pendingActions ?? 0,
                      icon: Bell,
                      iconClassName: 'text-secondary bg-secondary/10',
                  },
              ]
            : []),
        {
            id: 'completed-biddings',
            label: 'Completed Biddings',
            value: stats?.completedBiddings ?? 0,
            icon: CheckCircle,
            iconClassName: 'text-primary bg-primary/10',
        },
        {
            id: 'total-documents',
            label: 'Total Documents',
            value: stats?.totalDocuments ?? 0,
            icon: FileIcon,
            iconClassName: 'text-muted-foreground bg-muted/10',
        },
        ...(role === 'admin'
            ? [
                  {
                      id: 'total-logins',
                      label: 'Total Logins',
                      value: analytics?.user_activity?.login_patterns.total_logins ?? 0,
                      icon: Users,
                      iconClassName: 'text-primary bg-primary/10',
                  },
              ]
            : []),
    ];
    const recentActivityItems = recentActivities.map((activity) => ({
        ...activity,
        user: formatUserName(activity.user),
    }));
    const pendingActionItems = priorityActions.map(({ id, action, route }) => ({ id, action, route }));

    return (
        <AppLayout breadcrumbs={[{ title: content.title, href: dashboardUrl }]}>
            <Head title={content.title} />
            <div className="from-background to-muted/20 flex flex-1 flex-col gap-4 rounded-xl bg-linear-to-b p-4 sm:gap-6 sm:p-6">
                <HeroCard
                    icon={Activity}
                    title={content.title}
                    description={content.description}
                    actions={
                        <Link
                            href={procurementListUrl}
                            className="bg-secondary text-secondary-foreground hover:bg-secondary/90 inline-flex items-center rounded-md px-3 py-2 text-sm font-medium"
                        >
                            View procurements
                        </Link>
                    }
                />
                <StatsGrid items={statsItems} userRole={role} />
                {role === 'admin' && (
                    <Deferred
                        data="analytics"
                        fallback={
                            <Card>
                                <CardContent className="p-6 text-sm text-muted-foreground">
                                    Loading user activity analytics…
                                </CardContent>
                            </Card>
                        }
                    >
                        {analytics?.user_activity && <AdminActivityAnalytics analytics={analytics.user_activity} />}
                    </Deferred>
                )}
                <div className="grid grid-cols-1 gap-4 sm:gap-6 lg:grid-cols-5">
                    <ProcurementDistributionCard
                        className="lg:col-span-3"
                        data={procurementDistribution}
                        title="Procurement Distribution"
                        description="Distribution of procurements across stages and statuses"
                        errorState={buildErrorState(error, 'Unable to load procurement distribution')}
                    />
                    <StageDistributionCard
                        className="lg:col-span-2"
                        stageDistribution={stageDistribution}
                        errorState={buildErrorState(error, 'Unable to load stage distribution')}
                    />
                </div>
                {role === 'bac_secretariat' && (
                    <div className="grid grid-cols-1 gap-4 sm:gap-6 lg:grid-cols-3">
                        <Card className="lg:col-span-1">
                            <CardContent className="p-4">
                                <h2 className="mb-3 flex items-center gap-2 font-semibold">
                                    <Bell className="size-4" /> Priority Actions
                                </h2>
                                <PriorityActionsStack
                                    actions={pendingActionItems}
                                    errorState={buildErrorState(error, 'Unable to load priority actions')}
                                />
                            </CardContent>
                        </Card>
                        <RecentProcurementsTable
                            procurements={recentProcurementItems}
                            getViewProcurementHref={(procurement) =>
                                `${procurementListUrl}/${encodeURIComponent(String(procurement.id))}`
                            }
                            viewAllHref={procurementListUrl}
                            className="lg:col-span-2"
                            errorState={buildErrorState(error, 'Unable to load recent procurements')}
                        />
                    </div>
                )}
                {role !== 'bac_secretariat' && (
                    <RecentProcurementsTable
                        procurements={recentProcurementItems}
                        getViewProcurementHref={(procurement) =>
                            `${procurementListUrl}/${encodeURIComponent(String(procurement.id))}`
                        }
                        viewAllHref={procurementListUrl}
                        errorState={buildErrorState(error, 'Unable to load recent procurements')}
                    />
                )}
                <div className="grid grid-cols-1 gap-4 sm:gap-6 lg:grid-cols-2">
                    <RecentActivitiesList
                        title="Recent Activities"
                        icon={Activity}
                        activities={recentActivityItems}
                        getActivityHref={(activity) =>
                            `${procurementListUrl}/${encodeURIComponent(String(activity.id))}`
                        }
                        errorState={buildErrorState(error, 'Unable to load recent activities')}
                    />
                    {role !== 'admin' && role !== 'bac_chairman' && (
                        <ModeDistributionCard
                            modeStatistics={modeStatistics}
                            title="Procurement Mode Distribution"
                            description="Procurement mode usage and NGPA breakdown"
                            variant="chart"
                            errorState={buildErrorState(error, 'Unable to load mode distribution')}
                        />
                    )}
                </div>
                {error && (
                    <p role="alert" className="text-destructive text-sm">
                        {error}
                    </p>
                )}
            </div>
        </AppLayout>
    );
}
