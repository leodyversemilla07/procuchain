import { HeroCard } from '@/components/hero-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import AppLayout from '@/layouts/app-layout';
import { Head, Link } from '@inertiajs/react';
import { formatDistanceToNow, parseISO } from 'date-fns';
import { ArrowLeft, ShieldAlert } from 'lucide-react';

interface FieldDifference {
    field: string;
    old_value: unknown;
    new_value: unknown;
}

interface BreachDetail {
    id: number;
    stream: string;
    stream_key: string;
    txid: string | null;
    violation_type: string;
    severity: string;
    database_snapshot: Record<string, unknown> | null;
    blockchain_snapshot: Record<string, unknown> | null;
    field_differences: FieldDifference[] | null;
    recovery_status: string;
    created_at: string;
    blockchain_data: Record<string, unknown> | null;
}

interface PageProps {
    breachId: number;
    breach: BreachDetail | null;
    error?: string | null;
}

const severityVariant: Record<string, 'default' | 'secondary' | 'destructive' | 'outline'> = {
    critical: 'destructive',
    high: 'default',
    medium: 'secondary',
    low: 'outline',
};

function SnapshotCard({ title, description, value }: { title: string; description: string; value: unknown }) {
    if (value == null) return null;

    return (
        <Card>
            <CardHeader>
                <CardTitle>{title}</CardTitle>
                <CardDescription>{description}</CardDescription>
            </CardHeader>
            <CardContent>
                <pre className="bg-muted max-h-96 overflow-auto rounded-md p-3 text-xs">
                    {JSON.stringify(value, null, 2)}
                </pre>
            </CardContent>
        </Card>
    );
}

export default function BreachDetailPage({ breachId, breach, error }: PageProps) {
    return (
        <AppLayout
            breadcrumbs={[
                { title: 'Admin', href: '/admin/dashboard' },
                { title: 'Integrity Breaches', href: '/admin/integrity-breaches' },
                { title: `Breach #${breachId}`, href: '#' },
            ]}
        >
            <Head title={`Breach #${breachId}`} />
            <div className="flex h-full flex-1 flex-col gap-4 p-4 sm:gap-6 sm:p-6">
                <HeroCard
                    icon={ShieldAlert}
                    title={
                        <span className="flex items-center gap-2">
                            Breach Detail
                            {breach && (
                                <Badge variant={severityVariant[breach.severity] ?? 'outline'}>{breach.severity}</Badge>
                            )}
                        </span>
                    }
                    description={breach ? `${breach.stream_key} · ${breach.stream}` : `Integrity breach #${breachId}`}
                    actions={
                        <Button variant="outline" render={<Link href="/admin/integrity-breaches" />}>
                            <ArrowLeft />
                            Back to breaches
                        </Button>
                    }
                />

                {error ? (
                    <Card className="border-destructive">
                        <CardHeader>
                            <CardTitle className="text-destructive">Breach unavailable</CardTitle>
                            <CardDescription>{error}</CardDescription>
                        </CardHeader>
                    </Card>
                ) : breach ? (
                    <>
                        <Card>
                            <CardHeader>
                                <CardTitle>Breach Information</CardTitle>
                            </CardHeader>
                            <CardContent className="grid gap-4 text-sm sm:grid-cols-2 lg:grid-cols-3">
                                <div>
                                    <p className="text-muted-foreground">Violation</p>
                                    <p className="font-medium">{breach.violation_type}</p>
                                </div>
                                <div>
                                    <p className="text-muted-foreground">Status</p>
                                    <Badge variant={breach.recovery_status === 'restored' ? 'default' : 'secondary'}>
                                        {breach.recovery_status}
                                    </Badge>
                                </div>
                                <div>
                                    <p className="text-muted-foreground">Detected</p>
                                    <p title={breach.created_at}>
                                        {formatDistanceToNow(parseISO(breach.created_at), { addSuffix: true })}
                                    </p>
                                </div>
                                <div>
                                    <p className="text-muted-foreground">Stream</p>
                                    <p className="font-medium">{breach.stream}</p>
                                </div>
                                <div>
                                    <p className="text-muted-foreground">Record key</p>
                                    <p className="font-medium">{breach.stream_key}</p>
                                </div>
                                <div className="min-w-0">
                                    <p className="text-muted-foreground">Transaction ID</p>
                                    <code className="block break-all">{breach.txid ?? 'Not available'}</code>
                                </div>
                            </CardContent>
                        </Card>

                        <Card>
                            <CardHeader>
                                <CardTitle>Field Differences</CardTitle>
                                <CardDescription>
                                    Recorded values from the blockchain and database snapshots.
                                </CardDescription>
                            </CardHeader>
                            <CardContent>
                                {breach.field_differences?.length ? (
                                    <div className="flex flex-col gap-3">
                                        {breach.field_differences.map((difference, index) => (
                                            <div key={`${difference.field}-${index}`} className="rounded-md border p-3">
                                                <p className="mb-2 font-medium">{difference.field}</p>
                                                <div className="grid gap-2 sm:grid-cols-2">
                                                    <div className="bg-primary/5 rounded p-2 text-xs">
                                                        <p className="text-primary">Blockchain</p>
                                                        <pre className="mt-1 break-all whitespace-pre-wrap">
                                                            {JSON.stringify(difference.old_value, null, 2)}
                                                        </pre>
                                                    </div>
                                                    <div className="bg-destructive/5 rounded p-2 text-xs">
                                                        <p className="text-destructive">Database</p>
                                                        <pre className="mt-1 break-all whitespace-pre-wrap">
                                                            {JSON.stringify(difference.new_value, null, 2)}
                                                        </pre>
                                                    </div>
                                                </div>
                                            </div>
                                        ))}
                                    </div>
                                ) : (
                                    <p className="text-muted-foreground text-sm">No field differences were recorded.</p>
                                )}
                            </CardContent>
                        </Card>

                        <div className="grid gap-4 lg:grid-cols-2">
                            <SnapshotCard
                                title="Database Snapshot"
                                description="Database state captured when the breach was detected."
                                value={breach.database_snapshot}
                            />
                            <SnapshotCard
                                title="Blockchain Snapshot"
                                description="Blockchain state captured during verification."
                                value={breach.blockchain_snapshot}
                            />
                            <SnapshotCard
                                title="Current Blockchain Data"
                                description="Latest available source record from the configured MultiChain node."
                                value={breach.blockchain_data}
                            />
                        </div>
                    </>
                ) : null}
            </div>
        </AppLayout>
    );
}
