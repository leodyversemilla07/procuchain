import { HeroCard } from '@/components/hero-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import AppLayout from '@/layouts/app-layout';
import { Head, Link } from '@inertiajs/react';
import { ArrowLeft, FileSearch } from 'lucide-react';

interface IntegrityAuditLog {
    id: number;
    stream: string;
    stream_key: string;
    txid: string | null;
    revision_number: number | null;
    parent_txid: string | null;
    violation_type: string;
    severity: string;
    field_differences: unknown;
    mirror_snapshot: unknown;
    chain_snapshot: unknown;
    recovery_status: string;
    recovered_at: string | null;
    recovery_result: unknown;
    record_id: number | null;
    verification_run_id: string | null;
    source: string;
    revision_lineage: unknown;
    created_at: string;
}

function JsonPanel({ title, value }: { title: string; value: unknown }) {
    return (
        <Card>
            <CardHeader>
                <CardTitle className="text-base">{title}</CardTitle>
            </CardHeader>
            <CardContent>
                <pre className="bg-muted max-h-[32rem] overflow-auto rounded-md p-4 text-xs leading-relaxed">
                    {JSON.stringify(value ?? null, null, 2)}
                </pre>
            </CardContent>
        </Card>
    );
}

export default function IntegrityAuditLogDetail({ log }: { log: IntegrityAuditLog }) {
    return (
        <AppLayout
            breadcrumbs={[
                { title: 'Admin', href: '/admin/dashboard' },
                { title: 'Integrity Audit Logs', href: '/admin/integrity-audit-logs' },
                { title: `Entry #${log.id}`, href: `/admin/integrity-audit-logs/detail/${log.id}` },
            ]}
        >
            <Head title={`Integrity Audit Entry #${log.id}`} />
            <div className="flex h-full flex-1 flex-col gap-4 p-4 sm:gap-6 sm:p-6">
                <HeroCard
                    icon={FileSearch}
                    title={`Integrity Audit Entry #${log.id}`}
                    description={`${log.violation_type.replaceAll('_', ' ')} for ${log.stream_key} in ${log.stream}.`}
                    actions={
                        <Button variant="outline" render={<Link href="/admin/integrity-audit-logs" />}>
                            <ArrowLeft />
                            Back to audit logs
                        </Button>
                    }
                />
                <Card>
                    <CardHeader>
                        <CardTitle className="text-base">Record details</CardTitle>
                    </CardHeader>
                    <CardContent className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                        <div>
                            <p className="text-muted-foreground text-xs">Severity</p>
                            <Badge variant={log.severity === 'critical' ? 'destructive' : 'secondary'}>
                                {log.severity}
                            </Badge>
                        </div>
                        <div>
                            <p className="text-muted-foreground text-xs">Recovery status</p>
                            <Badge variant="outline">{log.recovery_status}</Badge>
                        </div>
                        <div>
                            <p className="text-muted-foreground text-xs">Source</p>
                            <p>{log.source}</p>
                        </div>
                        <div>
                            <p className="text-muted-foreground text-xs">Transaction ID</p>
                            <p className="break-all font-mono text-xs">{log.txid ?? '—'}</p>
                        </div>
                        <div>
                            <p className="text-muted-foreground text-xs">Verification run</p>
                            <p className="break-all font-mono text-xs">{log.verification_run_id ?? '—'}</p>
                        </div>
                        <div>
                            <p className="text-muted-foreground text-xs">Detected at</p>
                            <p>{log.created_at}</p>
                        </div>
                        {log.recovered_at && (
                            <div>
                                <p className="text-muted-foreground text-xs">Recovered at</p>
                                <p>{log.recovered_at}</p>
                            </div>
                        )}
                    </CardContent>
                </Card>
                <div className="grid gap-4 xl:grid-cols-2">
                    <JsonPanel title="Field differences" value={log.field_differences} />
                    <JsonPanel title="Mirror snapshot" value={log.mirror_snapshot} />
                    <JsonPanel title="Blockchain snapshot" value={log.chain_snapshot} />
                    <JsonPanel title="Recovery result" value={log.recovery_result} />
                    <JsonPanel title="Revision lineage" value={log.revision_lineage} />
                </div>
            </div>
        </AppLayout>
    );
}
