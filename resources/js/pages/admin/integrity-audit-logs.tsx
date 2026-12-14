import { HeroCard } from '@/components/hero-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Input } from '@/components/ui/input';
import {
    Pagination,
    PaginationContent,
    PaginationEllipsis,
    PaginationItem,
    PaginationLink,
    PaginationNext,
    PaginationPrevious,
} from '@/components/ui/pagination';
import {
    Select,
    SelectContent,
    SelectGroup,
    SelectItem,
    SelectLabel,
    SelectTrigger,
    SelectValue,
} from '@/components/ui/select';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AppLayout from '@/layouts/app-layout';
import { Head, Link, router } from '@inertiajs/react';
import { cn } from 'cn';
import { formatDistanceToNow, parseISO } from 'date-fns';
import { CheckCircle2, Clock, ScrollText, SearchX, ShieldAlert, XCircle } from 'lucide-react';
import { useState } from 'react';

interface AuditLogRecord {
    id: number;
    stream: string;
    stream_key: string;
    txid: string | null;
    violation_type: string;
    severity: string;
    field_differences: Array<Record<string, unknown>> | null;
    mirror_snapshot: Record<string, unknown> | null;
    chain_snapshot: Record<string, unknown> | null;
    recovery_status: string;
    recovered_at: string | null;
    recovery_result: Record<string, unknown> | null;
    record_id: number | null;
    verification_run_id: string | null;
    source: string;
    revision_number: number | null;
    parent_txid: string | null;
    revision_lineage: string[] | null;
    created_at: string;
}

interface PageLink {
    url: string | null;
    label: string;
    active: boolean;
}

interface Paginator<T> {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    links: PageLink[];
}

interface PageProps {
    logs: Paginator<AuditLogRecord>;
    filters: {
        violation_type: string | null;
        stream_key: string | null;
        verification_run_id: string | null;
        severity: string | null;
        recovery_status: string | null;
        source: string | null;
    };
    violationTypes: Record<string, string>;
    recoveryStatuses: Record<string, string>;
    severityLevels: Record<string, string>;
    sources: Record<string, string>;
}

const severityVariant: Record<string, 'default' | 'secondary' | 'destructive' | 'outline'> = {
    critical: 'destructive',
    high: 'default',
    medium: 'secondary',
    low: 'outline',
};

const recoveryIcon = {
    pending: Clock,
    restored: CheckCircle2,
    failed: XCircle,
    skipped: ScrollText,
} as const;

function filterItems(allLabel: string, labels: Record<string, string>) {
    return [{ value: null, label: allLabel }, ...Object.entries(labels).map(([value, label]) => ({ value, label }))];
}

export default function IntegrityAuditLogs({
    logs,
    filters,
    violationTypes,
    recoveryStatuses,
    severityLevels,
    sources,
}: PageProps) {
    const [violationType, setViolationType] = useState(filters.violation_type ?? '');
    const [severity, setSeverity] = useState(filters.severity ?? '');
    const [recoveryStatus, setRecoveryStatus] = useState(filters.recovery_status ?? '');
    const [source, setSource] = useState(filters.source ?? '');
    const [streamKey, setStreamKey] = useState(filters.stream_key ?? '');
    const [runId, setRunId] = useState(filters.verification_run_id ?? '');

    const violationTypeItems = filterItems('All types', violationTypes);
    const severityItems = filterItems('All severities', severityLevels);
    const recoveryStatusItems = filterItems('All statuses', recoveryStatuses);
    const sourceItems = filterItems('All sources', sources);

    const applyFilters = () => {
        const query: Record<string, string> = {};
        if (violationType) query.violation_type = violationType;
        if (severity) query.severity = severity;
        if (recoveryStatus) query.recovery_status = recoveryStatus;
        if (source) query.source = source;
        if (streamKey) query.stream_key = streamKey;
        if (runId) query.verification_run_id = runId;
        router.get('/admin/integrity-audit-logs', query, { preserveState: true, replace: true });
    };

    const clearFilters = () => {
        setViolationType('');
        setSeverity('');
        setRecoveryStatus('');
        setSource('');
        setStreamKey('');
        setRunId('');
        router.get('/admin/integrity-audit-logs', {}, { preserveState: true, replace: true });
    };

    const hasAppliedFilters = Object.values(filters).some(Boolean);
    const pendingCount = logs.data.filter((log) => log.recovery_status === 'pending').length;
    const criticalCount = logs.data.filter((log) => log.severity === 'critical').length;
    const restoredCount = logs.data.filter((log) => log.recovery_status === 'restored').length;

    return (
        <AppLayout
            breadcrumbs={[
                { title: 'Admin', href: '/admin/dashboard' },
                { title: 'Integrity Audit Logs', href: '/admin/integrity-audit-logs' },
            ]}
        >
            <Head title="Integrity Audit Logs" />
            <div className="flex h-full flex-1 flex-col gap-4 p-4 sm:gap-6 sm:p-6">
                <HeroCard
                    icon={ScrollText}
                    title="Integrity Audit Logs"
                    description="Forensic history of integrity checks, detected violations, and recovery outcomes."
                />
                <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 sm:gap-4 lg:grid-cols-4">
                    {[
                        { label: 'Total Entries', value: logs.total, icon: ScrollText, iconClassName: 'bg-muted' },
                        { label: 'Pending on Page', value: pendingCount, icon: Clock, iconClassName: 'bg-secondary' },
                        {
                            label: 'Critical on Page',
                            value: criticalCount,
                            icon: ShieldAlert,
                            iconClassName: 'bg-destructive/10 text-destructive',
                        },
                        {
                            label: 'Restored on Page',
                            value: restoredCount,
                            icon: CheckCircle2,
                            iconClassName: 'bg-primary/10 text-primary',
                        },
                    ].map(({ label, value, icon: Icon, iconClassName }) => (
                        <Card key={label} className="shadow-sm">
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
                <Card>
                    <CardHeader>
                        <CardTitle className="text-base">Filters</CardTitle>
                    </CardHeader>
                    <CardContent className="flex flex-wrap items-center gap-3">
                        <Select
                            items={violationTypeItems}
                            value={violationType || null}
                            onValueChange={(value) => setViolationType(value ?? '')}
                        >
                            <SelectTrigger className="w-full max-w-48" aria-label="Filter by violation type">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectGroup>
                                    <SelectLabel>Violation types</SelectLabel>
                                    {violationTypeItems.map((item) => (
                                        <SelectItem key={item.value} value={item.value}>
                                            {item.label}
                                        </SelectItem>
                                    ))}
                                </SelectGroup>
                            </SelectContent>
                        </Select>
                        <Select
                            items={severityItems}
                            value={severity || null}
                            onValueChange={(value) => setSeverity(value ?? '')}
                        >
                            <SelectTrigger className="w-full max-w-48" aria-label="Filter by severity">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectGroup>
                                    <SelectLabel>Severity levels</SelectLabel>
                                    {severityItems.map((item) => (
                                        <SelectItem key={item.value} value={item.value}>
                                            {item.label}
                                        </SelectItem>
                                    ))}
                                </SelectGroup>
                            </SelectContent>
                        </Select>
                        <Select
                            items={recoveryStatusItems}
                            value={recoveryStatus || null}
                            onValueChange={(value) => setRecoveryStatus(value ?? '')}
                        >
                            <SelectTrigger className="w-full max-w-48" aria-label="Filter by recovery status">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectGroup>
                                    <SelectLabel>Recovery statuses</SelectLabel>
                                    {recoveryStatusItems.map((item) => (
                                        <SelectItem key={item.value} value={item.value}>
                                            {item.label}
                                        </SelectItem>
                                    ))}
                                </SelectGroup>
                            </SelectContent>
                        </Select>
                        <Select
                            items={sourceItems}
                            value={source || null}
                            onValueChange={(value) => setSource(value ?? '')}
                        >
                            <SelectTrigger className="w-full max-w-48" aria-label="Filter by source">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectGroup>
                                    <SelectLabel>Sources</SelectLabel>
                                    {sourceItems.map((item) => (
                                        <SelectItem key={item.value} value={item.value}>
                                            {item.label}
                                        </SelectItem>
                                    ))}
                                </SelectGroup>
                            </SelectContent>
                        </Select>
                        <Input
                            value={streamKey}
                            onChange={(event) => setStreamKey(event.target.value)}
                            placeholder="PR / stream key"
                            className="w-48"
                        />
                        <Input
                            value={runId}
                            onChange={(event) => setRunId(event.target.value)}
                            placeholder="Verification run ID"
                            className="w-56"
                        />
                        <Button onClick={applyFilters}>Apply</Button>
                        <Button variant="outline" onClick={clearFilters}>
                            Clear
                        </Button>
                    </CardContent>
                </Card>
                <Card>
                    <CardHeader>
                        <CardTitle className="text-base">{logs.total.toLocaleString()} audit records</CardTitle>
                    </CardHeader>
                    <CardContent className="p-0">
                        {logs.data.length === 0 ? (
                            <Empty>
                                <EmptyHeader>
                                    <EmptyMedia variant="icon">
                                        {hasAppliedFilters ? <SearchX /> : <ScrollText />}
                                    </EmptyMedia>
                                    <EmptyTitle>
                                        {hasAppliedFilters ? 'No matching audit records' : 'No audit records yet'}
                                    </EmptyTitle>
                                    <EmptyDescription>
                                        {hasAppliedFilters
                                            ? 'Try changing your filters to find integrity audit records.'
                                            : 'Detected integrity violations and recovery outcomes will appear here.'}
                                    </EmptyDescription>
                                </EmptyHeader>
                                {hasAppliedFilters && (
                                    <EmptyContent>
                                        <Button variant="outline" onClick={clearFilters}>
                                            Clear filters
                                        </Button>
                                    </EmptyContent>
                                )}
                            </Empty>
                        ) : (
                            <Table>
                                <TableHeader>
                                    <TableRow>
                                        <TableHead>Detected</TableHead>
                                        <TableHead>Severity</TableHead>
                                        <TableHead>Violation</TableHead>
                                        <TableHead>Stream / Key</TableHead>
                                        <TableHead>Recovery</TableHead>
                                        <TableHead>Source</TableHead>
                                        <TableHead />
                                    </TableRow>
                                </TableHeader>
                                <TableBody>
                                    {logs.data.map((log) => {
                                        const RecoveryIcon =
                                            recoveryIcon[log.recovery_status as keyof typeof recoveryIcon] ??
                                            ScrollText;
                                        return (
                                            <TableRow key={log.id}>
                                                <TableCell className="whitespace-nowrap" title={log.created_at}>
                                                    {formatDistanceToNow(parseISO(log.created_at), { addSuffix: true })}
                                                </TableCell>
                                                <TableCell>
                                                    <Badge variant={severityVariant[log.severity] ?? 'outline'}>
                                                        {log.severity}
                                                    </Badge>
                                                </TableCell>
                                                <TableCell>
                                                    {violationTypes[log.violation_type] ?? log.violation_type}
                                                </TableCell>
                                                <TableCell>
                                                    <div className="font-mono text-xs">{log.stream}</div>
                                                    <div className="text-muted-foreground font-mono text-xs">
                                                        {log.stream_key}
                                                    </div>
                                                </TableCell>
                                                <TableCell>
                                                    <Badge variant="outline">
                                                        <RecoveryIcon className="mr-1" />
                                                        {recoveryStatuses[log.recovery_status] ?? log.recovery_status}
                                                    </Badge>
                                                </TableCell>
                                                <TableCell>{sources[log.source] ?? log.source}</TableCell>
                                                <TableCell>
                                                    <Button
                                                        variant="ghost"
                                                        size="sm"
                                                        nativeButton={false}
                                                        render={
                                                            <Link
                                                                href={`/admin/integrity-audit-logs/detail/${log.id}`}
                                                            />
                                                        }
                                                    >
                                                        Details
                                                    </Button>
                                                </TableCell>
                                            </TableRow>
                                        );
                                    })}
                                </TableBody>
                            </Table>
                        )}
                    </CardContent>
                    {logs.last_page > 1 && (
                        <div className="flex flex-wrap items-center justify-between gap-3 p-4">
                            <span className="text-muted-foreground text-sm">
                                Page {logs.current_page} of {logs.last_page}
                            </span>
                            <Pagination className="mx-0 w-auto">
                                <PaginationContent>
                                    {logs.links.map((link, index) => {
                                        const label = link.label.includes('Previous')
                                            ? 'Previous'
                                            : link.label.includes('Next')
                                              ? 'Next'
                                              : link.label;
                                        if (label === 'Previous')
                                            return (
                                                <PaginationItem key={index}>
                                                    <PaginationPrevious href={link.url ?? undefined} />
                                                </PaginationItem>
                                            );
                                        if (label === 'Next')
                                            return (
                                                <PaginationItem key={index}>
                                                    <PaginationNext href={link.url ?? undefined} />
                                                </PaginationItem>
                                            );
                                        if (label.includes('...'))
                                            return (
                                                <PaginationItem key={index}>
                                                    <PaginationEllipsis />
                                                </PaginationItem>
                                            );
                                        return (
                                            <PaginationItem key={index}>
                                                <PaginationLink href={link.url ?? undefined} isActive={link.active}>
                                                    {label}
                                                </PaginationLink>
                                            </PaginationItem>
                                        );
                                    })}
                                </PaginationContent>
                            </Pagination>
                        </div>
                    )}
                </Card>
            </div>
        </AppLayout>
    );
}
