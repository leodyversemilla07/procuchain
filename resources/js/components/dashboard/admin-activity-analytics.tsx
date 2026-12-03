import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { ChartContainer, ChartTooltip, ChartTooltipContent } from '@/components/ui/chart';
import { Bar, BarChart, CartesianGrid, Line, LineChart, XAxis, YAxis } from 'recharts';

export interface UserActivityAnalytics {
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

const loginChartConfig = {
    logins: { label: 'Logins', color: 'var(--chart-1)' },
    successful: { label: 'Successful', color: 'var(--chart-2)' },
};

const roleChartConfig = {
    logins: { label: 'Logins', color: 'var(--chart-3)' },
};

export function AdminActivityAnalytics({ analytics }: { analytics: UserActivityAnalytics }) {
    const loginTrend = Object.entries(analytics.login_patterns.daily_login_trend).map(([date, logins]) => ({
        date,
        logins,
        successful: Math.round((logins * analytics.login_patterns.success_rate) / 100),
    }));
    const roleActivity = Object.entries(analytics.role_activity).map(([role, logins]) => ({
        role: role.replaceAll('_', ' '),
        logins,
    }));

    return (
        <section className="flex flex-col gap-4" aria-labelledby="user-activity-heading">
            <div>
                <h2 id="user-activity-heading" className="text-lg font-semibold">
                    User Activity Analytics
                </h2>
                <p className="text-muted-foreground text-sm">Login and security activity over the last 30 days.</p>
            </div>

            <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
                <MetricCard label="Active users" value={analytics.overview.total_active_users} detail={`${analytics.overview.growth_rate.toFixed(2)}% vs. prior period`} />
                <MetricCard label="Total logins" value={analytics.login_patterns.total_logins} detail={`${analytics.login_patterns.successful_logins} successful`} />
                <MetricCard label="Security score" value={`${analytics.security_metrics.security_score.toFixed(1)}%`} detail={`${analytics.login_patterns.failed_logins} failed login attempts`} />
                <MetricCard label="2FA adoption" value={`${analytics.security_metrics.two_factor_adoption_rate.toFixed(1)}%`} detail={`${analytics.security_metrics.suspicious_ip_count} suspicious IPs`} />
            </div>

            <div className="grid grid-cols-1 gap-4 xl:grid-cols-2">
                <Card>
                    <CardHeader>
                        <CardTitle>Login activity</CardTitle>
                        <CardDescription>{analytics.login_patterns.success_rate.toFixed(1)}% successful logins</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <ChartContainer config={loginChartConfig} className="h-64 w-full">
                            <LineChart data={loginTrend} accessibilityLayer>
                                <CartesianGrid vertical={false} />
                                <XAxis dataKey="date" tickLine={false} axisLine={false} minTickGap={24} />
                                <YAxis allowDecimals={false} />
                                <ChartTooltip content={<ChartTooltipContent />} />
                                <Line dataKey="logins" type="monotone" stroke="var(--color-logins)" strokeWidth={2} dot={false} />
                                <Line dataKey="successful" type="monotone" stroke="var(--color-successful)" strokeWidth={2} dot={false} />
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
                        <CardDescription>Successful sign-ins and recorded session duration</CardDescription>
                    </CardHeader>
                    <CardContent className="grid grid-cols-2 gap-4 text-sm">
                        <div>
                            <p className="text-muted-foreground">Total sessions</p>
                            <p className="text-2xl font-semibold">{analytics.session_analytics.total_sessions}</p>
                        </div>
                        <div>
                            <p className="text-muted-foreground">Still active</p>
                            <p className="text-2xl font-semibold">{analytics.session_analytics.active_sessions}</p>
                        </div>
                        <div>
                            <p className="text-muted-foreground">Average duration</p>
                            <p className="text-2xl font-semibold">{analytics.session_analytics.average_session_duration.toFixed(1)} min</p>
                        </div>
                        <div>
                            <p className="text-muted-foreground">Peak login hour</p>
                            <p className="text-2xl font-semibold">{analytics.login_patterns.peak_hours[0]?.formatted_hour ?? '—'}</p>
                        </div>
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle>Daily active users</CardTitle>
                        <CardDescription>Unique users with successful sign-ins</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <ChartContainer config={{ active_users: { label: 'Active users', color: 'var(--chart-4)' } }} className="h-64 w-full">
                            <BarChart data={analytics.daily_activity} accessibilityLayer>
                                <CartesianGrid vertical={false} />
                                <XAxis dataKey="date" tickLine={false} axisLine={false} minTickGap={24} />
                                <YAxis allowDecimals={false} />
                                <ChartTooltip content={<ChartTooltipContent />} />
                                <Bar dataKey="active_users" fill="var(--color-active_users)" radius={4} />
                            </BarChart>
                        </ChartContainer>
                    </CardContent>
                </Card>
            </div>
        </section>
    );
}

function MetricCard({ label, value, detail }: { label: string; value: string | number; detail: string }) {
    return (
        <Card>
            <CardContent className="p-4">
                <p className="text-muted-foreground text-sm">{label}</p>
                <p className="text-2xl font-semibold">{value}</p>
                <p className="text-muted-foreground text-xs">{detail}</p>
            </CardContent>
        </Card>
    );
}
