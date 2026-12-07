import { HeroCard } from '@/components/hero-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import AppLayout from '@/layouts/app-layout';
import { Head, Link } from '@inertiajs/react';
import { formatDistanceToNow, parseISO } from 'date-fns';
import { ArrowLeft, CheckCircle2, Clock, FileSearch, ShieldAlert } from 'lucide-react';

interface Violation {
    id: number;
    stream: string;
    stream_key: string;
    txid: string | null;
    violation_type: string;
    severity: string;
    field_differences: Array<{ field: string; old_value: unknown; new_value: unknown }> | null;
    mirror_snapshot: Record<string, unknown> | null;
    chain_snapshot: Record<string, unknown> | null;
    recovery_status: string;
    created_at: string;
}

interface VerificationReport {
    run_id: string;
    summary: {
        total_violations: number;
        critical: number;
        high: number;
        medium: number;
        low: number;
        restored: number;
        pending: number;
        by_type: Record<string, number>;
    };
    violations: Violation[];
}

interface PageProps {
    runId: string;
    report: VerificationReport;
}

const severityVariant: Record<string, 'default' | 'secondary' | 'destructive' | 'outline'> = {
    critical: 'destructive',
    high: 'default',
    medium: 'secondary',
    low: 'outline',
};

const violationLabels: Record<string, string> = {
    hash_mismatch: 'Hash Mismatch',
    content_mismatch: 'Content Mismatch',
    unauthorized_publisher: 'Unauthorized Publisher',
    row_deleted: 'Row Deleted',
    user_address_tampered: 'User Address Tampered',
    unauthorized_record: 'Unauthorized Record',
};

function Snapshot({ title, value }: { title: string; value: unknown }) {
    if (value == null) return null;

    return (
        <div>
            <h4 className="mb-2 text-sm font-medium">{title}</h4>
            <pre className="bg-muted max-h-56 overflow-auto rounded-md p-3 text-xs">
                {JSON.stringify(value, null, 2)}
            </pre>
        </div>
    );
}

export default function VerificationReportPage({ runId, report }: PageProps) {
    return (
        <AppLayout
            breadcrumbs={[
                { title: 'Admin', href: '/admin/dashboard' },
                { title: 'Integrity Audit Logs', href: '/admin/integrity-audit-logs' },
                { title: 'Verification Report', href: '#' },
            ]}
        >
            <Head title={`Verification Report · ${runId}`} />
            <div className="flex h-full flex-1 flex-col gap-4 p-4 sm:gap-6 sm:p-6">
                <HeroCard
                    icon={FileSearch}
                    title="Verification Run Report"
                    description={
                        <span>
                            Run ID: <code className="text-xs">{runId}</code>
                        </span>
                    }
                    actions={
                        <Button
                            variant="outline"
                            nativeButton={false}
                            render={<Link href="/admin/integrity-audit-logs" />}
                        >
                            <ArrowLeft />
                            Back to audit logs
                        </Button>
                    }
                />

                <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                    <Card>
                        <CardHeader className="pb-2">
                            <CardTitle className="text-muted-foreground text-sm">Total Violations</CardTitle>
                        </CardHeader>
                        <CardContent className="text-3xl font-bold">{report.summary.total_violations}</CardContent>
                    </Card>
                    <Card>
                        <CardHeader className="pb-2">
                            <CardTitle className="text-destructive flex items-center gap-2 text-sm">
                                <ShieldAlert className="size-4" />
                                Critical
                            </CardTitle>
                        </CardHeader>
                        <CardContent className="text-destructive text-3xl font-bold">
                            {report.summary.critical}
                        </CardContent>
                    </Card>
                    <Card>
                        <CardHeader className="pb-2">
                            <CardTitle className="text-primary flex items-center gap-2 text-sm">
                                <CheckCircle2 className="size-4" />
                                Restored
                            </CardTitle>
                        </CardHeader>
                        <CardContent className="text-primary text-3xl font-bold">{report.summary.restored}</CardContent>
                    </Card>
                    <Card>
                        <CardHeader className="pb-2">
                            <CardTitle className="text-muted-foreground flex items-center gap-2 text-sm">
                                <Clock className="size-4" />
                                Pending
                            </CardTitle>
                        </CardHeader>
                        <CardContent className="text-3xl font-bold">{report.summary.pending}</CardContent>
                    </Card>
                </div>

                <Card>
                    <CardHeader>
                        <CardTitle>Violation Breakdown</CardTitle>
                        <CardDescription>Counts from this verification run, grouped by violation type.</CardDescription>
                    </CardHeader>
                    <CardContent className="grid gap-6 sm:grid-cols-2">
                        <div className="flex flex-col gap-2">
                            <h3 className="text-muted-foreground text-sm font-medium">By Type</h3>
                            {Object.entries(report.summary.by_type).length ? (
                                Object.entries(report.summary.by_type).map(([type, count]) => (
                                    <div key={type} className="flex items-center justify-between">
                                        <span className="text-sm">{violationLabels[type] ?? type}</span>
                                        <Badge variant="outline" className="font-mono">
                                            {count}
                                        </Badge>
                                    </div>
                                ))
                            ) : (
                                <p className="text-muted-foreground text-sm">No violations were recorded.</p>
                            )}
                        </div>
                        <div className="flex flex-col gap-2">
                            <h3 className="text-muted-foreground text-sm font-medium">By Severity</h3>
                            {(
                                [
                                    ['Critical', report.summary.critical, 'destructive'],
                                    ['High', report.summary.high, 'default'],
                                    ['Medium', report.summary.medium, 'secondary'],
                                    ['Low', report.summary.low, 'outline'],
                                ] as const
                            )
                                .filter(([, count]) => count > 0)
                                .map(([label, count, variant]) => (
                                    <div key={label} className="flex items-center justify-between">
                                        <span className="text-sm">{label}</span>
                                        <Badge variant={variant} className="font-mono">
                                            {count}
                                        </Badge>
                                    </div>
                                ))}
                        </div>
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle>Violations ({report.violations.length})</CardTitle>
                        <CardDescription>
                            Expand a record to review its snapshots and field differences.
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        {report.violations.length === 0 ? (
                            <Empty>
                                <EmptyMedia>
                                    <CheckCircle2 className="text-primary size-12" />
                                </EmptyMedia>
                                <EmptyHeader>
                                    <EmptyTitle>No Violations</EmptyTitle>
                                    <EmptyDescription>
                                        This verification run found no integrity violations.
                                    </EmptyDescription>
                                </EmptyHeader>
                            </Empty>
                        ) : (
                            <div className="flex flex-col gap-3">
                                {report.violations.map((violation) => (
                                    <details key={violation.id} className="rounded-lg border">
                                        <summary className="hover:bg-muted/50 flex cursor-pointer list-none flex-wrap items-center justify-between gap-3 p-4">
                                            <div className="flex flex-wrap items-center gap-3">
                                                <Badge variant={severityVariant[violation.severity] ?? 'outline'}>
                                                    {violation.severity}
                                                </Badge>
                                                <span className="font-medium">
                                                    {violationLabels[violation.violation_type] ??
                                                        violation.violation_type}
                                                </span>
                                                <span className="text-muted-foreground text-sm">
                                                    {violation.stream_key}
                                                </span>
                                            </div>
                                            <Badge
                                                variant={
                                                    violation.recovery_status === 'restored' ? 'default' : 'secondary'
                                                }
                                            >
                                                {violation.recovery_status}
                                            </Badge>
                                        </summary>
                                        <div className="flex flex-col gap-4 border-t p-4">
                                            <div className="grid gap-4 text-sm sm:grid-cols-2">
                                                <div>
                                                    <p className="text-muted-foreground">Stream</p>
                                                    <p className="font-mono">{violation.stream}</p>
                                                </div>
                                                <div>
                                                    <p className="text-muted-foreground">Detected</p>
                                                    <p title={violation.created_at}>
                                                        {formatDistanceToNow(parseISO(violation.created_at), {
                                                            addSuffix: true,
                                                        })}
                                                    </p>
                                                </div>
                                                <div className="sm:col-span-2">
                                                    <p className="text-muted-foreground">Transaction ID</p>
                                                    <code className="break-all">
                                                        {violation.txid ?? 'Not available'}
                                                    </code>
                                                </div>
                                            </div>

                                            {violation.field_differences?.length ? (
                                                <div className="flex flex-col gap-2">
                                                    <h3 className="text-sm font-medium">Field Differences</h3>
                                                    {violation.field_differences.map((difference, index) => (
                                                        <div
                                                            key={`${difference.field}-${index}`}
                                                            className="grid gap-2 rounded-md border p-3 sm:grid-cols-3"
                                                        >
                                                            <p className="font-mono text-xs">{difference.field}</p>
                                                            <pre className="bg-primary/5 overflow-auto rounded p-2 text-xs">
                                                                {JSON.stringify(difference.old_value, null, 2)}
                                                            </pre>
                                                            <pre className="bg-destructive/5 overflow-auto rounded p-2 text-xs">
                                                                {JSON.stringify(difference.new_value, null, 2)}
                                                            </pre>
                                                        </div>
                                                    ))}
                                                </div>
                                            ) : null}

                                            <div className="grid gap-4 lg:grid-cols-2">
                                                <Snapshot
                                                    title="Blockchain Snapshot"
                                                    value={violation.chain_snapshot}
                                                />
                                                <Snapshot title="Database Snapshot" value={violation.mirror_snapshot} />
                                            </div>
                                            <div>
                                                <Button
                                                    variant="outline"
                                                    nativeButton={false}
                                                    render={
                                                        <Link
                                                            href={`/admin/integrity-audit-logs/detail/${violation.id}`}
                                                        />
                                                    }
                                                >
                                                    Review audit record
                                                </Button>
                                            </div>
                                        </div>
                                    </details>
                                ))}
                            </div>
                        )}
                    </CardContent>
                </Card>
            </div>
        </AppLayout>
    );
}
