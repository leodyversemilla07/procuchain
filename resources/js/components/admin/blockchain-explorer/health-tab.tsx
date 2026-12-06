import { Badge } from '@/components/ui/badge';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import type { HealthStatus } from '@/types';
import { Activity, AlertCircle, CheckCircle, FileText, Shield, XCircle } from 'lucide-react';

interface HealthTabProps {
    health: HealthStatus | null;
    isHealthy: boolean;
}

export function HealthTab({ health, isHealthy }: HealthTabProps) {
    if (!health) {
        return (
            <Card>
                <CardContent>
                    <Empty>
                        <EmptyHeader>
                            <EmptyMedia variant="icon">
                                <Shield />
                            </EmptyMedia>
                            <EmptyTitle>Health Data Unavailable</EmptyTitle>
                            <EmptyDescription>
                                Health monitoring data is currently not available. Please check your blockchain connection and try refreshing the
                                page.
                            </EmptyDescription>
                        </EmptyHeader>
                    </Empty>
                </CardContent>
            </Card>
        );
    }

    return (
        <div className="flex flex-col gap-6">
            {/* Overall Health Status */}
            <Card className={isHealthy ? 'border-primary/30 bg-primary/5' : 'border-destructive/30 bg-destructive/5'}>
                <CardHeader>
                    <div className="flex items-center justify-between">
                        <div className="flex items-center gap-3">
                            {isHealthy ? <CheckCircle className="text-primary" /> : <XCircle className="text-destructive" />}
                            <div>
                                <CardTitle className="text-2xl">{isHealthy ? 'System Healthy' : 'System Unhealthy'}</CardTitle>
                                <CardDescription>Last checked: {new Date(health.checked_at).toLocaleString()}</CardDescription>
                            </div>
                        </div>
                        <Badge variant={isHealthy ? 'default' : 'destructive'} className="px-4 py-2 text-lg">
                            {health.status.toUpperCase()}
                        </Badge>
                    </div>
                </CardHeader>
            </Card>

            <div className="grid gap-6 md:grid-cols-2">
                {/* Queue Metrics */}
                <Card>
                    <CardHeader>
                        <div className="flex items-center gap-2">
                            <Activity />
                            <CardTitle>Queue Status</CardTitle>
                        </div>
                        <CardDescription>Background job processing metrics</CardDescription>
                    </CardHeader>
                    <CardContent className="flex flex-col gap-3 p-4 sm:p-6">
                        <div className="flex justify-between text-sm">
                            <span className="text-muted-foreground">Pending Jobs</span>
                            <Badge variant="secondary">{health.queue.pending_jobs}</Badge>
                        </div>
                        <div className="flex justify-between text-sm">
                            <span className="text-muted-foreground">Failed Jobs (24h)</span>
                            <Badge variant={health.queue.failed_jobs_24h > 0 ? 'destructive' : 'secondary'}>{health.queue.failed_jobs_24h}</Badge>
                        </div>

                        {health.queue.failed_jobs_24h > 0 && (
                            <div className="bg-destructive/10 dark:bg-destructive/10/20 rounded-lg border border-red-200 p-3 wrap-break-word dark:border-red-900">
                                <p className="text-destructive dark:text-destructive text-sm">
                                    {health.queue.failed_jobs_24h} job{health.queue.failed_jobs_24h !== 1 ? 's' : ''} failed in the last 24 hours.
                                    Check the failed jobs queue for details.
                                </p>
                            </div>
                        )}
                    </CardContent>
                </Card>

                {/* Document Metrics */}
                <Card>
                    <CardHeader>
                        <div className="flex items-center gap-2">
                            <FileText />
                            <CardTitle>Document Publishing</CardTitle>
                        </div>
                        <CardDescription>Documents waiting for or missing their blockchain write</CardDescription>
                    </CardHeader>
                    <CardContent className="flex flex-col gap-3 p-4 sm:p-6">
                        <div className="flex justify-between text-sm">
                            <span className="text-muted-foreground">Pending (1h)</span>
                            <Badge variant={health.documents.pending_1h > 0 ? 'secondary' : 'secondary'}>
                                {health.documents.pending_1h}
                            </Badge>
                        </div>
                        <div className="flex justify-between text-sm">
                            <span className="text-muted-foreground">Failed (24h)</span>
                            <Badge variant={health.documents.failed_24h > 0 ? 'destructive' : 'secondary'}>{health.documents.failed_24h}</Badge>
                        </div>

                        {health.documents.failed_24h > 0 && (
                            <div className="bg-destructive/10 dark:bg-destructive/10/20 rounded-lg border border-red-200 p-3 wrap-break-word dark:border-red-900">
                                <p className="text-destructive dark:text-destructive text-sm">
                                    {health.documents.failed_24h} document{health.documents.failed_24h !== 1 ? 's' : ''} could not be written to the
                                    blockchain in the last 24 hours.
                                </p>
                            </div>
                        )}
                    </CardContent>
                </Card>
            </div>

            {/* Recommendations */}
            {(!isHealthy || health.queue.failed_jobs_24h > 0 || health.documents.failed_24h > 0) && (
                <Card className="bg-muted/50/50 dark:bg-muted/50/20 border-amber-200 dark:border-amber-900">
                    <CardHeader>
                        <div className="flex items-center gap-2">
                            <AlertCircle />
                            <CardTitle>Recommended Actions</CardTitle>
                        </div>
                    </CardHeader>
                    <CardContent className="p-4 sm:p-6">
                        <ul className="flex list-inside list-disc flex-col gap-2 text-sm wrap-break-word">
                            {!isHealthy && <li>The blockchain node did not answer - check the node and its RPC credentials.</li>}
                            {health.queue.failed_jobs_24h > 0 && (
                                <li>
                                    Review failed jobs with <code className="dark:bg-muted/10 rounded bg-black/10 px-1 py-0.5 text-xs">queue:failed</code>
                                </li>
                            )}
                            {health.documents.failed_24h > 0 && <li>Retry the documents that failed to publish to the blockchain.</li>}
                        </ul>
                    </CardContent>
                </Card>
            )}
        </div>
    );
}
