import { ErrorState } from '@/components/error-state';
import { HeroCard } from '@/components/hero-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import {
    ChartContainer,
    ChartLegend,
    ChartLegendContent,
    ChartTooltip,
    ChartTooltipContent,
    type ChartConfig,
} from '@/components/ui/chart';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import AppLayout from '@/layouts/app-layout';
import { formatRelativeDate, truncateAtWord } from '@/lib/utils';
import { buildErrorState, deduplicateProcurements, formatStageName, formatUserName } from '@/utils/dashboard';
import type { PageProps } from '@inertiajs/core';
import { Deferred, Head, Link, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import {
    Activity,
    ArrowRight,
    Bell,
    CheckCircle,
    CheckIcon,
    ChevronRight,
    ExternalLinkIcon,
    EyeIcon,
    FileIcon,
    FileText,
    FileUpIcon,
    PlusIcon,
    Users,
    type LucideIcon,
} from 'lucide-react';
import { useMemo, useState } from 'react';
import { Bar, BarChart, CartesianGrid, Line, LineChart, Pie, PieChart, XAxis, YAxis } from 'recharts';

interface UserActivityAnalytics {
    overview: {
        total_active_users: number;
        growth_rate: number;
    };
    login_patterns: {
        total_logins: number;
        successful_logins: number;
        failed_logins: number;
        success_rate: number;
        peak_hours: { hour: number; count: number; formatted_hour: string }[];
        daily_login_trend: Record<string, number>;
    };
    role_activity: Record<string, number>;
    session_analytics: {
        average_session_duration: number;
        total_sessions: number;
        active_sessions: number;
        session_breakdown_by_hour: Record<string, number>;
    };
    security_metrics: {
        security_score: number;
        failed_login_rate: number;
        suspicious_ip_count: number;
        two_factor_adoption_rate: number;
    };
    daily_activity: { date: string; active_users: number }[];
    generated_at: string;
}

interface ModeDistributionItem {
    mode: string;
    label: string;
    count: number;
    percentage: number;
}

interface RecentProcurementItem {
    id: string | number;
    title: string;
    stage: string;
    status: string;
}

interface RecentActivityItem {
    id: string | number;
    title?: string | null;
    action: string;
    date: string;
    user: string;
    stage?: string | null;
}

type DistributionKey = 'stage' | 'status';

const distributionViews = ['stage', 'status'] as const;

const countChartConfig: ChartConfig = {
    count: { label: 'Count', color: 'var(--chart-1)' },
};

const loginChartConfig = {
    logins: { label: 'Logins', color: 'var(--chart-1)' },
    successful: { label: 'Successful', color: 'var(--chart-2)' },
};

const roleChartConfig = {
    logins: { label: 'Logins', color: 'var(--chart-3)' },
};

const activityIcons: Record<string, LucideIcon> = {
    upload: FileUpIcon,
    document: FileUpIcon,
    stage: ArrowRight,
    transition: ArrowRight,
    'pre-procurement': FileText,
    decision: CheckCircle,
    publish: ExternalLinkIcon,
    complete: CheckIcon,
    submit: PlusIcon,
    add: PlusIcon,
    review: FileText,
    evaluate: FileText,
};

const calculateDistribution = (items: RecentProcurementItem[], key: DistributionKey) => {
    return items.reduce<Record<string, number>>((accumulator, item) => {
        const bucket = item[key];
        if (!bucket) {
            return accumulator;
        }

        accumulator[bucket] = (accumulator[bucket] || 0) + 1;

        return accumulator;
    }, {});
};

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
    modeStatistics: { distribution: ModeDistributionItem[] };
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
    const [distributionView, setDistributionView] = useState<DistributionKey>('stage');
    const distributions = useMemo(
        () => ({
            stage: calculateDistribution(procurementDistribution, 'stage'),
            status: calculateDistribution(procurementDistribution, 'status'),
        }),
        [procurementDistribution],
    );
    const distributionBars = Object.entries(distributions[distributionView]).map(([name, count]) => ({ name, count }));
    const stagePieData = useMemo(() => {
        const counts = procurementDistribution.reduce<Record<string, number>>((distribution, procurement) => {
            const stage = formatStageName(procurement.stage);
            distribution[stage] = (distribution[stage] ?? 0) + 1;
            return distribution;
        }, {});
        return Object.entries(counts).map(([stage, count], index) => ({
            stage,
            count,
            fill: `var(--chart-${(index % 5) + 1})`,
        }));
    }, [procurementDistribution]);
    const stageTotal = stagePieData.reduce((total, row) => total + row.count, 0);
    const stageChartConfig: ChartConfig = {
        ...countChartConfig,
        ...Object.fromEntries(stagePieData.map(({ stage, fill }) => [stage, { label: stage, color: fill }])),
    };

    const modePieData = (modeStatistics?.distribution ?? []).map((item, index) => ({
        ...item,
        fill: `var(--chart-${(index % 5) + 1})`,
    }));
    const modeTotal = modePieData.reduce((total, row) => total + row.count, 0);
    const modeChartConfig: ChartConfig = {
        ...countChartConfig,
        ...Object.fromEntries(modePieData.map(({ mode, label, fill }) => [mode, { label, color: fill }])),
    };

    const userActivity = analytics?.user_activity;
    const loginTrend = userActivity
        ? Object.entries(userActivity.login_patterns.daily_login_trend).map(([date, logins]) => ({
              date,
              logins,
              successful: Math.round((logins * userActivity.login_patterns.success_rate) / 100),
          }))
        : [];
    const roleActivity = userActivity
        ? Object.entries(userActivity.role_activity).map(([role, logins]) => ({
              role: role.replaceAll('_', ' '),
              logins,
          }))
        : [];

    const recentProcurementItems = useMemo(
        () =>
            deduplicateProcurements(recentProcurements).map((procurement) => ({
                ...procurement,
                stageLabel: truncateAtWord(procurement.stage, 18),
                statusLabel: truncateAtWord(procurement.status, 14),
            })),
        [recentProcurements],
    );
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
                <div
                    className={cn(
                        'grid grid-cols-1 gap-3 sm:grid-cols-2 sm:gap-4',
                        statsItems.length >= 4 ? 'lg:grid-cols-4' : 'lg:grid-cols-3',
                    )}
                >
                    {statsItems.map(({ id, label, value, icon: Icon, iconClassName }) => (
                        <Card key={id} className="shadow-sm">
                            <CardContent className="p-3 sm:p-4">
                                <div className="flex items-center justify-between">
                                    <div>
                                        <p className="text-muted-foreground text-xs font-medium sm:text-sm">{label}</p>
                                        <p className="text-xl font-bold sm:text-2xl">{value}</p>
                                    </div>
                                    <div className={cn('rounded-full p-1.5 sm:p-2', iconClassName)}>
                                        <Icon />
                                    </div>
                                </div>
                            </CardContent>
                        </Card>
                    ))}
                </div>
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
                        {userActivity && (
                            <section className="flex flex-col gap-4" aria-labelledby="user-activity-heading">
                                <div>
                                    <h2 id="user-activity-heading" className="text-lg font-semibold">
                                        User Activity Analytics
                                    </h2>
                                    <p className="text-muted-foreground text-sm">
                                        Login and security activity over the last 30 days.
                                    </p>
                                </div>

                                <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
                                    {[
                                        {
                                            label: 'Active users',
                                            value: userActivity.overview.total_active_users,
                                            detail: `${userActivity.overview.growth_rate.toFixed(2)}% vs. prior period`,
                                        },
                                        {
                                            label: 'Total logins',
                                            value: userActivity.login_patterns.total_logins,
                                            detail: `${userActivity.login_patterns.successful_logins} successful`,
                                        },
                                        {
                                            label: 'Security score',
                                            value: `${userActivity.security_metrics.security_score.toFixed(1)}%`,
                                            detail: `${userActivity.login_patterns.failed_logins} failed login attempts`,
                                        },
                                        {
                                            label: '2FA adoption',
                                            value: `${userActivity.security_metrics.two_factor_adoption_rate.toFixed(1)}%`,
                                            detail: `${userActivity.security_metrics.suspicious_ip_count} suspicious IPs`,
                                        },
                                    ].map(({ label, value, detail }) => (
                                        <Card key={label}>
                                            <CardContent className="p-4">
                                                <p className="text-muted-foreground text-sm">{label}</p>
                                                <p className="text-2xl font-semibold">{value}</p>
                                                <p className="text-muted-foreground text-xs">{detail}</p>
                                            </CardContent>
                                        </Card>
                                    ))}
                                </div>

                                <div className="grid grid-cols-1 gap-4 xl:grid-cols-2 [&>*]:min-w-0">
                                    <Card>
                                        <CardHeader>
                                            <CardTitle>Login activity</CardTitle>
                                            <CardDescription>
                                                {userActivity.login_patterns.success_rate.toFixed(1)}% successful logins
                                            </CardDescription>
                                        </CardHeader>
                                        <CardContent>
                                            <ChartContainer config={loginChartConfig} className="h-64 w-full">
                                                <LineChart data={loginTrend} accessibilityLayer>
                                                    <CartesianGrid vertical={false} />
                                                    <XAxis
                                                        dataKey="date"
                                                        tickLine={false}
                                                        axisLine={false}
                                                        minTickGap={24}
                                                    />
                                                    <YAxis allowDecimals={false} />
                                                    <ChartTooltip content={<ChartTooltipContent />} />
                                                    <Line
                                                        dataKey="logins"
                                                        type="monotone"
                                                        stroke="var(--color-logins)"
                                                        strokeWidth={2}
                                                        dot={false}
                                                    />
                                                    <Line
                                                        dataKey="successful"
                                                        type="monotone"
                                                        stroke="var(--color-successful)"
                                                        strokeWidth={2}
                                                        dot={false}
                                                    />
                                                </LineChart>
                                            </ChartContainer>
                                        </CardContent>
                                    </Card>

                                    <Card>
                                        <CardHeader>
                                            <CardTitle>Logins by role</CardTitle>
                                            <CardDescription>Login attempts grouped by assigned role</CardDescription>
                                        </CardHeader>
                                        <CardContent>
                                            <ChartContainer config={roleChartConfig} className="h-64 w-full">
                                                <BarChart data={roleActivity} accessibilityLayer>
                                                    <CartesianGrid vertical={false} />
                                                    <XAxis dataKey="role" tickLine={false} axisLine={false} />
                                                    <YAxis allowDecimals={false} />
                                                    <ChartTooltip content={<ChartTooltipContent />} />
                                                    <Bar dataKey="logins" fill="var(--color-logins)" radius={4} />
                                                </BarChart>
                                            </ChartContainer>
                                        </CardContent>
                                    </Card>

                                    <Card>
                                        <CardHeader>
                                            <CardTitle>Sessions</CardTitle>
                                            <CardDescription>
                                                Successful sign-ins and recorded session duration
                                            </CardDescription>
                                        </CardHeader>
                                        <CardContent className="grid grid-cols-2 gap-4 text-sm">
                                            <div>
                                                <p className="text-muted-foreground">Total sessions</p>
                                                <p className="text-2xl font-semibold">
                                                    {userActivity.session_analytics.total_sessions}
                                                </p>
                                            </div>
                                            <div>
                                                <p className="text-muted-foreground">Still active</p>
                                                <p className="text-2xl font-semibold">
                                                    {userActivity.session_analytics.active_sessions}
                                                </p>
                                            </div>
                                            <div>
                                                <p className="text-muted-foreground">Average duration</p>
                                                <p className="text-2xl font-semibold">
                                                    {userActivity.session_analytics.average_session_duration.toFixed(1)}{' '}
                                                    min
                                                </p>
                                            </div>
                                            <div>
                                                <p className="text-muted-foreground">Peak login hour</p>
                                                <p className="text-2xl font-semibold">
                                                    {userActivity.login_patterns.peak_hours[0]?.formatted_hour ?? '—'}
                                                </p>
                                            </div>
                                        </CardContent>
                                    </Card>

                                    <Card>
                                        <CardHeader>
                                            <CardTitle>Daily active users</CardTitle>
                                            <CardDescription>Unique users with successful sign-ins</CardDescription>
                                        </CardHeader>
                                        <CardContent>
                                            <ChartContainer
                                                config={{
                                                    active_users: { label: 'Active users', color: 'var(--chart-4)' },
                                                }}
                                                className="h-64 w-full"
                                            >
                                                <BarChart data={userActivity.daily_activity} accessibilityLayer>
                                                    <CartesianGrid vertical={false} />
                                                    <XAxis
                                                        dataKey="date"
                                                        tickLine={false}
                                                        axisLine={false}
                                                        minTickGap={24}
                                                    />
                                                    <YAxis allowDecimals={false} />
                                                    <ChartTooltip content={<ChartTooltipContent />} />
                                                    <Bar
                                                        dataKey="active_users"
                                                        fill="var(--color-active_users)"
                                                        radius={4}
                                                    />
                                                </BarChart>
                                            </ChartContainer>
                                        </CardContent>
                                    </Card>
                                </div>
                            </section>
                        )}
                    </Deferred>
                )}
                <div className="grid grid-cols-1 gap-4 sm:gap-6 lg:grid-cols-5">
                    <Card
                        className={cn(
                            'min-w-0 shadow-sm lg:col-span-3',
                            !error &&
                                distributionBars.length > 0 &&
                                'py-0 transition-shadow duration-300 hover:shadow-md',
                        )}
                    >
                        {error ? (
                            <CardContent className="p-6">
                                <ErrorState {...buildErrorState(error, 'Unable to load procurement distribution')} />
                            </CardContent>
                        ) : distributionBars.length === 0 ? (
                            <CardContent className="p-6">
                                <Empty>
                                    <EmptyHeader>
                                        <EmptyMedia variant="icon">
                                            <FileText />
                                        </EmptyMedia>
                                    </EmptyHeader>
                                    <EmptyTitle>No procurement data</EmptyTitle>
                                    <EmptyDescription>
                                        Distribution charts will populate once procurements have been recorded.
                                    </EmptyDescription>
                                </Empty>
                            </CardContent>
                        ) : (
                            <>
                                <CardHeader className="flex flex-col items-stretch border-b p-0! sm:flex-row">
                                    <div className="flex flex-1 flex-col justify-center gap-1 px-4 pt-4 pb-3 sm:px-6 sm:py-0!">
                                        <CardTitle className="text-base sm:text-lg">Procurement Distribution</CardTitle>
                                        <CardDescription className="text-xs sm:text-sm">
                                            Distribution of procurements across stages and statuses
                                        </CardDescription>
                                    </div>
                                    <div className="flex">
                                        {distributionViews.map((key) => {
                                            const distribution = distributions[key];
                                            const total = Object.values(distribution).reduce(
                                                (sum, count) => sum + count,
                                                0,
                                            );

                                            return (
                                                <button
                                                    key={key}
                                                    data-active={distributionView === key}
                                                    aria-pressed={distributionView === key}
                                                    className="data-[active=true]:bg-muted/50 hover:bg-muted/30 relative flex flex-1 flex-col justify-center gap-1 border-t px-4 py-4 text-left transition-all duration-200 even:border-l sm:border-t-0 sm:border-l sm:px-8 sm:py-6"
                                                    onClick={() => setDistributionView(key)}
                                                    type="button"
                                                >
                                                    <span className="text-muted-foreground text-xs capitalize">
                                                        {key} Distribution
                                                    </span>
                                                    <span className="text-lg leading-none font-bold sm:text-3xl">
                                                        {total.toLocaleString()}
                                                    </span>
                                                </button>
                                            );
                                        })}
                                    </div>
                                </CardHeader>
                                <CardContent className="px-2 sm:p-6">
                                    <ChartContainer
                                        config={countChartConfig}
                                        className="aspect-auto h-50 w-full sm:h-62.5 md:h-75"
                                    >
                                        <BarChart
                                            accessibilityLayer
                                            data={distributionBars}
                                            margin={{
                                                left: 12,
                                                right: 12,
                                            }}
                                        >
                                            <CartesianGrid vertical={false} />
                                            <XAxis
                                                dataKey="name"
                                                tickLine={false}
                                                axisLine={false}
                                                tickMargin={8}
                                                minTickGap={20}
                                                tickFormatter={(value: string) =>
                                                    value.length > 12 ? `${value.slice(0, 12)}...` : value
                                                }
                                            />
                                            <YAxis />
                                            <ChartTooltip
                                                content={
                                                    <ChartTooltipContent
                                                        className="w-50"
                                                        nameKey="count"
                                                        labelFormatter={(value) =>
                                                            `${distributionView.charAt(0).toUpperCase() + distributionView.slice(1)}: ${value}`
                                                        }
                                                    />
                                                }
                                            />
                                            <Bar dataKey="count" fill="var(--color-count)" radius={4} />
                                        </BarChart>
                                    </ChartContainer>
                                </CardContent>
                            </>
                        )}
                    </Card>
                    <Card
                        className={cn(
                            'min-w-0 shadow-sm lg:col-span-2',
                            !error && stageTotal && 'flex flex-col transition-shadow duration-300 hover:shadow-md',
                        )}
                    >
                        {error ? (
                            <CardContent className="p-6">
                                <ErrorState {...buildErrorState(error, 'Unable to load stage distribution')} />
                            </CardContent>
                        ) : !stageTotal ? (
                            <CardContent className="p-6">
                                <Empty>
                                    <EmptyHeader>
                                        <EmptyMedia variant="icon">
                                            <FileText />
                                        </EmptyMedia>
                                    </EmptyHeader>
                                    <EmptyTitle>No stage data available</EmptyTitle>
                                    <EmptyDescription>
                                        Once procurements progress through stages, their distribution will appear here.
                                    </EmptyDescription>
                                </Empty>
                            </CardContent>
                        ) : (
                            <>
                                <CardHeader className="items-center pb-0">
                                    <CardTitle className="text-base sm:text-lg">Procurement by Stage</CardTitle>
                                    <CardDescription className="text-xs sm:text-sm">
                                        Distribution of procurements across stages
                                    </CardDescription>
                                </CardHeader>
                                <CardContent className="flex-1 pb-0">
                                    <ChartContainer
                                        config={stageChartConfig}
                                        className="mx-auto aspect-square max-h-50 sm:max-h-62.5 md:max-h-75"
                                    >
                                        <PieChart>
                                            <ChartTooltip
                                                content={({ active, payload }) => {
                                                    if (active && payload && payload.length) {
                                                        const payloadItem = payload[0]
                                                            .payload as (typeof stagePieData)[number];
                                                        const percentage = (
                                                            (payloadItem.count / stageTotal) *
                                                            100
                                                        ).toFixed(1);

                                                        return (
                                                            <div className="border-border/50 bg-background rounded-lg border px-2.5 py-1.5 text-xs shadow-xl">
                                                                <div className="grid grid-cols-2 gap-2">
                                                                    <div className="flex flex-col">
                                                                        <span className="text-muted-foreground text-[0.70rem] uppercase">
                                                                            Stage
                                                                        </span>
                                                                        <span className="text-muted-foreground font-bold">
                                                                            {payloadItem.stage}
                                                                        </span>
                                                                    </div>
                                                                    <div className="flex flex-col">
                                                                        <span className="text-muted-foreground text-[0.70rem] uppercase">
                                                                            Count
                                                                        </span>
                                                                        <span className="font-bold">
                                                                            {payloadItem.count} ({percentage}%)
                                                                        </span>
                                                                    </div>
                                                                </div>
                                                            </div>
                                                        );
                                                    }

                                                    return null;
                                                }}
                                            />
                                            <Pie data={stagePieData} dataKey="count" nameKey="stage" />
                                            <div className="flex -translate-y-2 flex-wrap justify-center gap-4 *:flex *:items-center">
                                                <ChartLegend content={<ChartLegendContent nameKey="stage" />} />
                                            </div>
                                        </PieChart>
                                    </ChartContainer>
                                </CardContent>
                                <CardFooter className="flex-col gap-2 text-sm">
                                    <div className="flex items-center gap-2 leading-none font-medium">
                                        Stage distribution overview
                                    </div>
                                    <div className="text-muted-foreground leading-none">
                                        Showing current distribution across procurement stages
                                    </div>
                                </CardFooter>
                            </>
                        )}
                    </Card>
                </div>
                <div className={cn('grid grid-cols-1 gap-4 sm:gap-6', role === 'bac_secretariat' && 'lg:grid-cols-3')}>
                    {role === 'bac_secretariat' && (
                        <Card className="min-w-0 lg:col-span-1">
                            <CardContent className="p-4">
                                <h2 className="mb-3 flex items-center gap-2 font-semibold">
                                    <Bell className="size-4" /> Priority Actions
                                </h2>
                                {error ? (
                                    <ErrorState {...buildErrorState(error, 'Unable to load priority actions')} />
                                ) : !priorityActions.length ? (
                                    <Empty>
                                        <EmptyHeader>
                                            <EmptyMedia variant="icon">
                                                <CheckIcon />
                                            </EmptyMedia>
                                        </EmptyHeader>
                                        <EmptyTitle>No pending actions</EmptyTitle>
                                        <EmptyDescription>
                                            You're all caught up. We'll notify you when there's something that needs
                                            attention.
                                        </EmptyDescription>
                                    </Empty>
                                ) : (
                                    <div className="flex flex-col gap-4">
                                        {priorityActions.map((action) => (
                                            <Card
                                                key={`${action.id}-${action.action}`}
                                                className="border-l-primary group border-l-4 shadow-sm transition-all duration-300 hover:shadow-md"
                                            >
                                                <CardContent className="p-3 sm:p-4">
                                                    <h3 className="group-hover:text-primary truncate text-sm font-medium transition-colors duration-200 sm:text-base">
                                                        {action.action}
                                                    </h3>
                                                    <p className="text-muted-foreground my-1.5 truncate text-xs sm:my-2 sm:text-sm">
                                                        For: {action.id}
                                                    </p>
                                                    <Button
                                                        variant="secondary"
                                                        size="sm"
                                                        className="mt-2 w-full transition-all duration-200 hover:scale-[1.02]"
                                                        nativeButton={false}
                                                        render={<Link href={action.route} />}
                                                    >
                                                        Take Action
                                                    </Button>
                                                </CardContent>
                                            </Card>
                                        ))}
                                    </div>
                                )}
                            </CardContent>
                        </Card>
                    )}
                    <Card
                        className={cn(
                            'min-w-0 shadow-sm transition-shadow duration-300 hover:shadow-md',
                            role === 'bac_secretariat' && 'lg:col-span-2',
                        )}
                    >
                        <CardHeader className="flex flex-row items-center justify-between gap-0 pb-2">
                            <CardTitle className="flex items-center text-base font-semibold md:text-lg">
                                <FileText className="text-primary mr-2 transition-transform duration-200 group-hover:scale-110" />
                                Recent Procurements
                                {recentProcurementItems.length > 0 && ` (${recentProcurementItems.length})`}
                            </CardTitle>
                            {recentProcurementItems.length > 0 && (
                                <Link
                                    href={procurementListUrl}
                                    className="text-primary ml-2 flex shrink-0 items-center text-xs transition-all duration-200 hover:translate-x-1 hover:underline md:text-sm"
                                    prefetch="hover"
                                    cacheFor="1m"
                                >
                                    View all
                                    <ChevronRight className="ml-1" />
                                </Link>
                            )}
                        </CardHeader>
                        <CardContent>
                            {error ? (
                                <ErrorState {...buildErrorState(error, 'Unable to load recent procurements')} />
                            ) : !recentProcurementItems.length ? (
                                <Empty>
                                    <EmptyHeader>
                                        <EmptyMedia variant="icon">
                                            <FileText />
                                        </EmptyMedia>
                                    </EmptyHeader>
                                    <EmptyTitle>No procurement records yet</EmptyTitle>
                                    <EmptyDescription>
                                        Recent procurements will appear here after they are created.
                                    </EmptyDescription>
                                </Empty>
                            ) : (
                                <>
                                    {/* Mobile card layout */}
                                    <div className="flex flex-col gap-3 sm:hidden">
                                        {recentProcurementItems.map((procurement) => (
                                            <div
                                                key={procurement.id}
                                                className="bg-muted/30 hover:bg-muted/50 flex items-center justify-between rounded-lg border p-3 transition-colors duration-200"
                                            >
                                                <div className="min-w-0 flex-1">
                                                    <div className="flex items-center gap-2">
                                                        <span className="text-muted-foreground text-xs font-medium">
                                                            {procurement.id}
                                                        </span>
                                                        <span
                                                            className="max-w-40 truncate text-sm font-medium"
                                                            title={procurement.title}
                                                        >
                                                            {procurement.title}
                                                        </span>
                                                    </div>
                                                    <div className="mt-1.5 flex min-w-0 flex-wrap items-center gap-1.5">
                                                        <Badge
                                                            className="max-w-40 sm:max-w-none text-[10px] transition-all duration-200 hover:shadow-sm"
                                                            title={procurement.stageLabel.title}
                                                        >
                                                            {procurement.stageLabel.label}
                                                        </Badge>
                                                        <Badge
                                                            variant="outline"
                                                            className="max-w-40 sm:max-w-none text-[10px] transition-all duration-200 hover:shadow-sm"
                                                            title={procurement.statusLabel.title}
                                                        >
                                                            {procurement.statusLabel.label}
                                                        </Badge>
                                                    </div>
                                                </div>
                                                <Tooltip>
                                                    <TooltipTrigger
                                                        render={
                                                            <Button
                                                                variant="ghost"
                                                                size="sm"
                                                                className="size-8 p-0 transition-all duration-200 hover:scale-110"
                                                                nativeButton={false}
                                                                render={
                                                                    <Link
                                                                        href={`${procurementListUrl}/${encodeURIComponent(String(procurement.id))}`}
                                                                        aria-label={`View procurement ${procurement.id}`}
                                                                        prefetch="hover"
                                                                        cacheFor="1m"
                                                                    />
                                                                }
                                                            />
                                                        }
                                                    >
                                                        <EyeIcon />
                                                    </TooltipTrigger>
                                                    <TooltipContent>
                                                        <p>View Procurement Details</p>
                                                    </TooltipContent>
                                                </Tooltip>
                                            </div>
                                        ))}
                                    </div>

                                    {/* Desktop table layout */}
                                    <div className="hidden overflow-x-auto sm:block">
                                        <Table>
                                            <TableHeader>
                                                <TableRow>
                                                    <TableHead className="text-xs whitespace-nowrap sm:text-sm">
                                                        ID
                                                    </TableHead>
                                                    <TableHead className="text-xs whitespace-nowrap sm:text-sm">
                                                        Title
                                                    </TableHead>
                                                    <TableHead className="text-xs whitespace-nowrap sm:text-sm">
                                                        Stage
                                                    </TableHead>
                                                    <TableHead className="text-xs whitespace-nowrap sm:text-sm">
                                                        Status
                                                    </TableHead>
                                                    <TableHead className="text-right text-xs whitespace-nowrap sm:text-sm">
                                                        Actions
                                                    </TableHead>
                                                </TableRow>
                                            </TableHeader>
                                            <TableBody>
                                                {recentProcurementItems.map((procurement) => (
                                                    <TableRow
                                                        key={procurement.id}
                                                        className="hover:bg-muted/50 transition-colors duration-200"
                                                    >
                                                        <TableCell className="font-medium">{procurement.id}</TableCell>
                                                        <TableCell
                                                            className="max-w-35 truncate"
                                                            title={procurement.title}
                                                        >
                                                            {procurement.title}
                                                        </TableCell>
                                                        <TableCell>
                                                            <Badge
                                                                className="max-w-40 sm:max-w-none transition-all duration-200 hover:shadow-sm"
                                                                title={procurement.stageLabel.title}
                                                            >
                                                                {procurement.stageLabel.label}
                                                            </Badge>
                                                        </TableCell>
                                                        <TableCell>
                                                            <Badge
                                                                variant="outline"
                                                                className="max-w-40 sm:max-w-none transition-all duration-200 hover:shadow-sm"
                                                                title={procurement.statusLabel.title}
                                                            >
                                                                {procurement.statusLabel.label}
                                                            </Badge>
                                                        </TableCell>
                                                        <TableCell className="text-right">
                                                            <Tooltip>
                                                                <TooltipTrigger
                                                                    render={
                                                                        <Button
                                                                            variant="ghost"
                                                                            size="sm"
                                                                            className="h-8 px-2 transition-all duration-200 hover:scale-110"
                                                                            nativeButton={false}
                                                                            render={
                                                                                <Link
                                                                                    href={`${procurementListUrl}/${encodeURIComponent(String(procurement.id))}`}
                                                                                    aria-label={`View procurement ${procurement.id}`}
                                                                                    prefetch="hover"
                                                                                    cacheFor="1m"
                                                                                />
                                                                            }
                                                                        />
                                                                    }
                                                                >
                                                                    <EyeIcon />
                                                                </TooltipTrigger>
                                                                <TooltipContent>
                                                                    <p>View Procurement Details</p>
                                                                </TooltipContent>
                                                            </Tooltip>
                                                        </TableCell>
                                                    </TableRow>
                                                ))}
                                            </TableBody>
                                        </Table>
                                    </div>
                                </>
                            )}
                        </CardContent>
                    </Card>
                </div>
                <div className="grid grid-cols-1 gap-4 sm:gap-6 lg:grid-cols-2">
                    <Card className="min-w-0 shadow-sm transition-shadow duration-300 hover:shadow-md">
                        <CardHeader className="flex flex-row items-center justify-between gap-0 pb-2">
                            <CardTitle className="flex items-center text-base font-semibold md:text-lg">
                                <Activity className="text-primary mr-2 transition-transform duration-200 group-hover:scale-110" />
                                Recent Activities
                                {recentActivities.length > 0 && ` (${recentActivities.length})`}
                            </CardTitle>
                        </CardHeader>
                        <CardContent>
                            {error ? (
                                <ErrorState {...buildErrorState(error, 'Unable to load recent activities')} />
                            ) : !recentActivities.length ? (
                                <Empty>
                                    <EmptyHeader>
                                        <EmptyMedia variant="icon">
                                            <Activity />
                                        </EmptyMedia>
                                    </EmptyHeader>
                                    <EmptyTitle>No recent activities</EmptyTitle>
                                    <EmptyDescription>
                                        Activities will appear once procurement actions are taken.
                                    </EmptyDescription>
                                </Empty>
                            ) : (
                                <div className="flex flex-col gap-3">
                                    {recentActivities.map((activity, index) => {
                                        const ActionIcon =
                                            Object.entries(activityIcons).find(([key]) =>
                                                activity.action.toLowerCase().includes(key),
                                            )?.[1] ?? Activity;
                                        const isLast = index === recentActivities.length - 1;

                                        return (
                                            <div
                                                key={`${activity.id}-${index}`}
                                                className={cn(
                                                    'group transition-all duration-200 hover:translate-x-1',
                                                    !isLast && 'border-b pb-3',
                                                )}
                                            >
                                                <div className="flex items-start justify-between gap-2 sm:items-center">
                                                    <Link
                                                        href={`${procurementListUrl}/${encodeURIComponent(String(activity.id))}`}
                                                        className="text-primary group-hover:text-primary/80 min-w-0 flex-1 truncate text-sm font-medium transition-colors duration-200 hover:underline"
                                                    >
                                                        {activity.title || `Procurement #${activity.id}`}
                                                    </Link>
                                                    <span className="text-muted-foreground shrink-0 text-xs">
                                                        {formatRelativeDate(activity.date)}
                                                    </span>
                                                </div>
                                                <div className="mt-1.5 flex flex-col gap-1 sm:flex-row sm:items-center sm:justify-between">
                                                    <div className="flex items-center">
                                                        <Badge
                                                            variant="secondary"
                                                            className="mr-2 flex items-center gap-1 text-xs transition-all duration-200 group-hover:shadow-sm"
                                                        >
                                                            <ActionIcon />
                                                            <span>{activity.action}</span>
                                                        </Badge>
                                                        {activity.stage ? (
                                                            <span className="text-muted-foreground ml-1 text-xs">
                                                                in {activity.stage} stage
                                                            </span>
                                                        ) : null}
                                                    </div>
                                                    <span className="text-muted-foreground text-xs">
                                                        by {formatUserName(activity.user)}
                                                    </span>
                                                </div>
                                            </div>
                                        );
                                    })}
                                </div>
                            )}
                        </CardContent>
                    </Card>
                    {role !== 'admin' && role !== 'bac_chairman' && (
                        <Card
                            className={cn(
                                'min-w-0 shadow-sm',
                                !error && modeTotal && 'flex flex-col transition-shadow duration-300 hover:shadow-md',
                            )}
                        >
                            {error ? (
                                <CardContent className="p-6">
                                    <ErrorState {...buildErrorState(error, 'Unable to load mode distribution')} />
                                </CardContent>
                            ) : !modeTotal ? (
                                <CardContent className="p-6">
                                    <Empty>
                                        <EmptyHeader>
                                            <EmptyMedia variant="icon">
                                                <FileText />
                                            </EmptyMedia>
                                        </EmptyHeader>
                                        <EmptyTitle>No procurement mode data available</EmptyTitle>
                                        <EmptyDescription>
                                            Once procurements are initiated, their mode distribution will appear here.
                                        </EmptyDescription>
                                    </Empty>
                                </CardContent>
                            ) : (
                                <>
                                    <CardHeader className="items-center pb-0">
                                        <CardTitle className="text-base sm:text-lg">
                                            Procurement Mode Distribution
                                        </CardTitle>
                                        <CardDescription className="text-xs sm:text-sm">
                                            Procurement mode usage and NGPA breakdown
                                        </CardDescription>
                                    </CardHeader>
                                    <CardContent className="flex-1 pb-0">
                                        <ChartContainer
                                            config={modeChartConfig}
                                            className="mx-auto aspect-square max-h-50 sm:max-h-62.5 md:max-h-75"
                                        >
                                            <PieChart>
                                                <ChartTooltip
                                                    content={({ active, payload }) => {
                                                        if (active && payload && payload.length) {
                                                            const payloadItem = payload[0]
                                                                .payload as ModeDistributionItem & { fill: string };

                                                            return (
                                                                <div className="border-border/50 bg-background rounded-lg border px-2.5 py-1.5 text-xs shadow-xl">
                                                                    <div className="grid grid-cols-2 gap-2">
                                                                        <div className="flex flex-col">
                                                                            <span className="text-muted-foreground text-[0.70rem] uppercase">
                                                                                Mode
                                                                            </span>
                                                                            <span className="text-muted-foreground font-bold">
                                                                                {payloadItem.label}
                                                                            </span>
                                                                        </div>
                                                                        <div className="flex flex-col">
                                                                            <span className="text-muted-foreground text-[0.70rem] uppercase">
                                                                                Count
                                                                            </span>
                                                                            <span className="font-bold">
                                                                                {payloadItem.count} (
                                                                                {payloadItem.percentage}%)
                                                                            </span>
                                                                        </div>
                                                                    </div>
                                                                </div>
                                                            );
                                                        }

                                                        return null;
                                                    }}
                                                />
                                                <Pie data={modePieData} dataKey="count" nameKey="label" />
                                                <div className="flex -translate-y-2 flex-wrap justify-center gap-4 *:flex *:items-center">
                                                    <ChartLegend content={<ChartLegendContent nameKey="label" />} />
                                                </div>
                                            </PieChart>
                                        </ChartContainer>
                                    </CardContent>
                                    <CardFooter className="flex-col gap-2 text-sm">
                                        <div className="flex items-center gap-2 leading-none font-medium">
                                            Mode distribution overview
                                        </div>
                                        <div className="text-muted-foreground leading-none">
                                            Per NGPA IRR Sections 27-37
                                        </div>
                                    </CardFooter>
                                </>
                            )}
                        </Card>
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
