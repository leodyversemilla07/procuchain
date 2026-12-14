import { HeroCard } from '@/components/hero-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import AppLayout from '@/layouts/app-layout';
import { Head, Link, router } from '@inertiajs/react';
import { cn } from 'cn';
import { formatDistanceToNow, parseISO } from 'date-fns';
import {
    AlertTriangle,
    ArrowLeft,
    CheckCircle2,
    ChevronRight,
    Circle,
    Clock,
    FileSearch,
    GitBranch,
    User,
    Wrench,
} from 'lucide-react';
import { useState } from 'react';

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

interface RevisionNode {
    txid: string;
    revision_number: number;
    parent_txid: string | null;
    is_latest_revision: boolean;
    blocktime: string | null;
    publisher_address: string | null;
    data_hash: string;
    breach_detected_at: string | null;
    breach_type: string | null;
    repaired_at: string | null;
}

function truncateHash(hash: string, len = 8): string {
    if (!hash) return '—';
    if (hash.length <= len * 2 + 3) return hash;
    return `${hash.slice(0, len)}...${hash.slice(-len)}`;
}

function getRevisionStatus(revision: RevisionNode): 'current' | 'breached' | 'repaired' | 'normal' {
    if (revision.breach_detected_at && !revision.repaired_at) {
        return 'breached';
    }
    if (revision.repaired_at) {
        return 'repaired';
    }
    return revision.is_latest_revision ? 'current' : 'normal';
}

const REVISION_STATUS_STYLES = {
    current: {
        border: 'border-primary',
        bg: 'bg-primary/10',
        icon: CheckCircle2,
        iconColor: 'text-primary',
        label: 'Latest',
        badgeClass: 'bg-primary/20 text-primary',
    },
    breached: {
        border: 'border-destructive',
        bg: 'bg-destructive/10',
        icon: AlertTriangle,
        iconColor: 'text-destructive',
        label: 'Breached',
        badgeClass: 'bg-destructive/20 text-destructive',
    },
    repaired: {
        border: 'border-muted-foreground',
        bg: 'bg-muted/50',
        icon: CheckCircle2,
        iconColor: 'text-muted-foreground',
        label: 'Repaired',
        badgeClass: 'bg-muted text-muted-foreground',
    },
    normal: {
        border: 'border-border',
        bg: 'bg-muted',
        icon: Circle,
        iconColor: 'text-muted-foreground',
        label: 'Historical',
        badgeClass: 'bg-muted text-muted-foreground',
    },
};

function revisionChains(revisions: RevisionNode[]): RevisionNode[][] {
    const sorted = [...revisions].sort((a, b) => a.revision_number - b.revision_number);
    const root = sorted.find((revision) => revision.parent_txid === null);
    if (!root) return sorted.length ? [sorted] : [];

    const childrenByParent = new Map<string, RevisionNode[]>();
    for (const revision of sorted) {
        if (revision.parent_txid === null) continue;
        const children = childrenByParent.get(revision.parent_txid) ?? [];
        children.push(revision);
        childrenByParent.set(revision.parent_txid, children);
    }

    const chains: RevisionNode[][] = [];
    const visited = new Set<string>();
    const visit = (revision: RevisionNode, path: RevisionNode[]) => {
        if (visited.has(revision.txid)) return;
        visited.add(revision.txid);
        const chain = [...path, revision];
        const children = childrenByParent.get(revision.txid);
        if (!children?.length) {
            chains.push(chain);
            return;
        }
        for (const child of children) visit(child, chain);
    };

    visit(root, []);
    return chains;
}

function JsonPanel({ title, value }: { title: string; value: unknown }) {
    return (
        <Card>
            <CardHeader>
                <CardTitle className="text-base">{title}</CardTitle>
            </CardHeader>
            <CardContent>
                <pre className="bg-muted max-h-128 overflow-auto rounded-md p-4 text-xs leading-relaxed">
                    {JSON.stringify(value ?? null, null, 2)}
                </pre>
            </CardContent>
        </Card>
    );
}

export default function IntegrityAuditLogDetail({
    log,
    canRepair,
    revisionHistory = [],
}: {
    log: IntegrityAuditLog;
    canRepair: boolean;
    revisionHistory?: RevisionNode[];
}) {
    const [repairing, setRepairing] = useState(false);
    const [selectedTxid, setSelectedTxid] = useState<string | null>(null);
    const chains = revisionChains(revisionHistory);
    const selectedRevision = revisionHistory.find((revision) => revision.txid === selectedTxid);
    const selectedStatus = selectedRevision && REVISION_STATUS_STYLES[getRevisionStatus(selectedRevision)];

    const repair = () => {
        router.post(
            `/admin/integrity-audit-logs/${log.id}/repair`,
            {},
            {
                preserveScroll: true,
                onStart: () => setRepairing(true),
                onFinish: () => setRepairing(false),
            },
        );
    };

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
                        <div className="flex flex-wrap gap-2">
                            {canRepair && log.recovery_status === 'pending' && (
                                <Button variant="destructive" onClick={repair} disabled={repairing}>
                                    <Wrench />
                                    {repairing ? 'Repairing…' : 'Repair from Blockchain'}
                                </Button>
                            )}
                            <Button
                                variant="outline"
                                nativeButton={false}
                                render={<Link href="/admin/integrity-audit-logs" />}
                            >
                                <ArrowLeft />
                                Back to audit logs
                            </Button>
                        </div>
                    }
                />
                {log.recovery_status === 'pending' && !canRepair && (
                    <p className="text-muted-foreground text-sm">
                        This violation type needs manual review; automatic repair is not available.
                    </p>
                )}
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
                {revisionHistory.length > 0 && (
                    <Card className="min-w-0">
                        {chains.length === 0 ? (
                            <CardContent className="flex flex-col items-center justify-center py-8 text-center">
                                <GitBranch className="text-muted-foreground mb-3 size-10 opacity-50" />
                                <p className="text-muted-foreground text-sm">No revision history available</p>
                            </CardContent>
                        ) : (
                            <>
                                <CardHeader className="pb-3">
                                    <CardTitle className="flex items-center gap-2 text-base">
                                        <GitBranch />
                                        Revision Tree
                                    </CardTitle>
                                    <CardDescription>
                                        {revisionHistory.length} revision{revisionHistory.length !== 1 ? 's' : ''} •
                                        Click nodes for details
                                    </CardDescription>
                                </CardHeader>
                                <CardContent className="flex flex-col gap-4">
                                    <div className="overflow-x-auto pb-2">
                                        {chains.map((chain, chainIndex) => (
                                            <div key={chain.at(-1)?.txid} className="relative">
                                                {chainIndex > 0 && (
                                                    <div className="text-muted-foreground mb-2 text-xs italic">
                                                        Alternative revision path:
                                                    </div>
                                                )}
                                                <div className="flex items-start gap-2">
                                                    {chain.map((revision, index) => {
                                                        const styles =
                                                            REVISION_STATUS_STYLES[getRevisionStatus(revision)];
                                                        const StatusIcon = styles.icon;
                                                        const isCurrent =
                                                            revision.txid === log.txid || revision.is_latest_revision;
                                                        const isSelected = selectedTxid === revision.txid;
                                                        return (
                                                            <div key={revision.txid} className="flex items-start">
                                                                <button
                                                                    type="button"
                                                                    aria-pressed={isSelected}
                                                                    onClick={() =>
                                                                        setSelectedTxid(
                                                                            isSelected ? null : revision.txid,
                                                                        )
                                                                    }
                                                                    className={cn(
                                                                        'relative min-w-40 cursor-pointer rounded-lg border-2 p-3 text-left transition-all hover:shadow-md',
                                                                        styles.border,
                                                                        styles.bg,
                                                                        isCurrent &&
                                                                            'ring-2 ring-green-500/20 ring-offset-2 dark:ring-offset-gray-900',
                                                                        isSelected &&
                                                                            'ring-2 ring-blue-500/40 ring-offset-2 dark:ring-offset-gray-900',
                                                                    )}
                                                                >
                                                                    <div className="mb-2 flex items-center justify-between">
                                                                        <Badge
                                                                            variant="outline"
                                                                            className={cn(
                                                                                'font-mono text-xs',
                                                                                styles.badgeClass,
                                                                            )}
                                                                        >
                                                                            Rev #{revision.revision_number}
                                                                        </Badge>
                                                                        <StatusIcon className={styles.iconColor} />
                                                                    </div>

                                                                    <div className="mb-1">
                                                                        <code className="bg-background/50 rounded px-1 font-mono text-xs">
                                                                            {truncateHash(revision.txid, 6)}
                                                                        </code>
                                                                    </div>

                                                                    {revision.blocktime && (
                                                                        <div className="flex items-center gap-1 text-xs text-gray-500">
                                                                            <Clock />
                                                                            <span>
                                                                                {formatDistanceToNow(
                                                                                    parseISO(revision.blocktime),
                                                                                    { addSuffix: true },
                                                                                )}
                                                                            </span>
                                                                        </div>
                                                                    )}

                                                                    {revision.publisher_address && (
                                                                        <div className="mt-1 flex items-center gap-1 text-xs text-gray-500">
                                                                            <User />
                                                                            <span
                                                                                className="truncate"
                                                                                title={revision.publisher_address}
                                                                            >
                                                                                {truncateHash(
                                                                                    revision.publisher_address,
                                                                                    4,
                                                                                )}
                                                                            </span>
                                                                        </div>
                                                                    )}

                                                                    <div className="bg-background/30 mt-2 rounded px-2 py-1">
                                                                        <code className="font-mono text-[10px]">
                                                                            {truncateHash(revision.data_hash, 8)}
                                                                        </code>
                                                                    </div>
                                                                </button>
                                                                {index < chain.length - 1 && (
                                                                    <div
                                                                        className="text-muted-foreground flex items-center px-1 pt-4"
                                                                        aria-hidden="true"
                                                                    >
                                                                        <div className="bg-border h-0.5 w-6" />
                                                                        <ChevronRight className="size-4" />
                                                                    </div>
                                                                )}
                                                            </div>
                                                        );
                                                    })}
                                                </div>
                                            </div>
                                        ))}
                                    </div>
                                    {selectedRevision && selectedStatus && (
                                        <div className="bg-muted/30 rounded-lg border p-4">
                                            <div className="flex flex-col gap-3 text-sm">
                                                <div className="flex items-center gap-2">
                                                    <Badge
                                                        variant="outline"
                                                        className={cn('font-mono text-xs', selectedStatus.badgeClass)}
                                                    >
                                                        Rev #{selectedRevision.revision_number}
                                                    </Badge>
                                                    <span
                                                        className={cn('text-xs font-medium', selectedStatus.iconColor)}
                                                    >
                                                        {selectedStatus.label}
                                                    </span>
                                                </div>

                                                <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
                                                    <div>
                                                        <span className="text-muted-foreground text-xs">
                                                            Transaction ID
                                                        </span>
                                                        <code className="mt-0.5 block text-xs break-all">
                                                            {selectedRevision.txid}
                                                        </code>
                                                    </div>
                                                    {selectedRevision.blocktime && (
                                                        <div>
                                                            <span className="text-muted-foreground text-xs">
                                                                Block Time
                                                            </span>
                                                            <p className="mt-0.5 text-xs">
                                                                {new Date(selectedRevision.blocktime).toLocaleString()}
                                                            </p>
                                                        </div>
                                                    )}
                                                    {selectedRevision.publisher_address && (
                                                        <div>
                                                            <span className="text-muted-foreground text-xs">
                                                                Publisher
                                                            </span>
                                                            <code className="mt-0.5 block text-xs break-all">
                                                                {selectedRevision.publisher_address}
                                                            </code>
                                                        </div>
                                                    )}
                                                    <div>
                                                        <span className="text-muted-foreground text-xs">Data Hash</span>
                                                        <code className="mt-0.5 block text-xs break-all">
                                                            {selectedRevision.data_hash}
                                                        </code>
                                                    </div>
                                                </div>

                                                {selectedRevision.breach_type && (
                                                    <div className="bg-destructive/10 rounded-md p-2 text-xs">
                                                        <span className="text-destructive font-medium">Breach:</span>{' '}
                                                        <span className="text-destructive">
                                                            {selectedRevision.breach_type}
                                                        </span>
                                                    </div>
                                                )}

                                                {selectedRevision.repaired_at && (
                                                    <div className="bg-primary/10 rounded-md p-2 text-xs">
                                                        <span className="text-primary font-medium">Repaired:</span>{' '}
                                                        <span className="text-primary">
                                                            {formatDistanceToNow(
                                                                parseISO(selectedRevision.repaired_at),
                                                                { addSuffix: true },
                                                            )}
                                                        </span>
                                                    </div>
                                                )}
                                            </div>
                                        </div>
                                    )}
                                    <div className="border-t pt-3">
                                        <p className="text-muted-foreground mb-2 text-xs font-medium">Legend:</p>
                                        <div className="flex flex-wrap gap-3">
                                            {Object.entries(REVISION_STATUS_STYLES).map(([key, style]) => {
                                                const Icon = style.icon;
                                                return (
                                                    <div key={key} className="flex items-center gap-1 text-xs">
                                                        <Icon className={cn('size-3', style.iconColor)} />
                                                        <span>{style.label}</span>
                                                    </div>
                                                );
                                            })}
                                        </div>
                                    </div>
                                </CardContent>
                            </>
                        )}
                    </Card>
                )}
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
