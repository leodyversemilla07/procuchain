import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import type { HealthStatus } from '@/types';
import { Activity, AlertCircle, CheckCircle, Shield, XCircle } from 'lucide-react';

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
                                Health monitoring data is currently unavailable. Check the blockchain connection and retry.
                            </EmptyDescription>
                        </EmptyHeader>
                    </Empty>
                </CardContent>
            </Card>
        );
    }

    return (
        <div className="flex flex-col gap-6">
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
                            <Badge variant={health.queue.failed_jobs_24h > 0 ? 'destructive' : 'secondary'}>
                                {health.queue.failed_jobs_24h}
                            </Badge>
                        </div>
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <div className="flex items-center gap-2">
                            <Activity />
                            <CardTitle>Document Processing</CardTitle>
                        </div>
                        <CardDescription>Recent blockchain document jobs</CardDescription>
                    </CardHeader>
                    <CardContent className="flex flex-col gap-3 p-4 sm:p-6">
                        <div className="flex justify-between text-sm">
                            <span className="text-muted-foreground">Pending (1h)</span>
                            <Badge variant="secondary">{health.documents.pending_1h}</Badge>
                        </div>
                        <div className="flex justify-between text-sm">
                            <span className="text-muted-foreground">Failed (24h)</span>
                            <Badge variant={health.documents.failed_24h > 0 ? 'destructive' : 'secondary'}>
                                {health.documents.failed_24h}
                            </Badge>
                        </div>
                    </CardContent>
                </Card>
            </div>

            {(!isHealthy || health.queue.failed_jobs_24h > 0 || health.documents.failed_24h > 0) && (
                <Card className="border-amber-200 bg-muted/50 dark:border-amber-900 dark:bg-muted/20">
                    <CardHeader>
                        <div className="flex items-center gap-2">
                            <AlertCircle />
                            <CardTitle>Recommended Actions</CardTitle>
                        </div>
                    </CardHeader>
                    <CardContent className="p-4 sm:p-6">
                        <ul className="flex list-inside list-disc flex-col gap-2 text-sm wrap-break-word">
                            {!isHealthy && <li>Check blockchain node connectivity and RPC availability.</li>}
                            {health.queue.failed_jobs_24h > 0 && <li>Review failed jobs in the queue operations panel.</li>}
                            {health.documents.failed_24h > 0 && <li>Review failed document publication jobs.</li>}
                        </ul>
                    </CardContent>
                </Card>
            )}
        </div>
    );
}
