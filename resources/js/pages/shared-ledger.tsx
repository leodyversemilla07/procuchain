import { HeroCard } from '@/components/hero-card';
import { Alert } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Calendar } from '@/components/ui/calendar';
import { Card, CardContent, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Collapsible, CollapsibleContent } from '@/components/ui/collapsible';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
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
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import {
    Select,
    SelectContent,
    SelectGroup,
    SelectItem,
    SelectLabel,
    SelectTrigger,
    SelectValue,
} from '@/components/ui/select';
import { Spinner } from '@/components/ui/spinner';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AppLayout from '@/layouts/app-layout';
import { orderNodeIds } from '@/lib/network-topology';
import type { LedgerEntry, LedgerFilters, LedgerPagination, NodeOption, StreamOption } from '@/types/blockchain';
import { Head, router, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import { format, parseISO } from 'date-fns';
import {
    AlertTriangle,
    Archive,
    ArrowDownUp,
    BookOpen,
    BookOpenText,
    CalendarIcon,
    ChevronDown,
    ClipboardCopy,
    Download,
    ExternalLink,
    FileText,
    FilterX,
    GitBranch,
    type LucideIcon,
    Network,
    Pencil,
    RotateCcw,
    ScrollText,
    Server,
    ServerCrash,
    Shield,
    Trash2,
} from 'lucide-react';
import { Fragment, useCallback, useMemo, useState } from 'react';
import type { DateRange } from 'react-day-picker';
import { toast } from '@/components/ui/toast';

interface NodePurgeState {
    is_purged: boolean;
    was_explicitly_purged: boolean;
    partially_purged: boolean;
    unsubscribed_streams: string[];
    purge_reason?: string | null;
    purge_timestamp?: number | null;
    connection_error?: boolean;
    connection_error_message?: string | null;
}

interface SharedLedgerPageProps {
    entries: LedgerEntry[];
    pagination: LedgerPagination;
    available_streams: StreamOption[];
    available_nodes: NodeOption[];
    stream_totals: Record<string, number>;
    default_node: string;
    selected_node: string;
    node_purge_state: NodePurgeState | null;
    filters: LedgerFilters;
    error?: string | null;
}

const STREAM_CONFIG: Record<
    string,
    { label: string; variant: 'default' | 'secondary' | 'destructive' | 'outline'; icon: LucideIcon }
> = {
    'procurement.metadata': {
        label: 'Created / Updated',
        variant: 'secondary',
        icon: BookOpenText,
    },
    'procurement.status': {
        label: 'Status Change',
        variant: 'default',
        icon: GitBranch,
    },
    'procurement.documents': { label: 'Document', variant: 'outline', icon: FileText },
    'procurement.corrections': {
        label: 'Document Correction',
        variant: 'destructive',
        icon: AlertTriangle,
    },
    'procurement.metadata.corrections': {
        label: 'Metadata Correction',
        variant: 'secondary',
        icon: Pencil,
    },
    'procurement.archive': { label: 'Archive', variant: 'outline', icon: Archive },
    'procurement.events': { label: 'Event', variant: 'secondary', icon: ScrollText },
    'file.data': { label: 'File Data', variant: 'outline', icon: FileText },
    'file.metadata': { label: 'File Meta', variant: 'outline', icon: FileText },
    'file.chunks': { label: 'File Chunk', variant: 'outline', icon: FileText },
};

const getStreamConfig = (stream: string) =>
    STREAM_CONFIG[stream] ?? { label: stream, variant: 'outline' as const, icon: ScrollText };

const NODE_STATUS_LABELS = {
    reachable: 'Reachable',
    unreachable: 'Unreachable',
    purged: 'Purged',
} as const;

function copyTxid(txid: string) {
    navigator.clipboard
        .writeText(txid)
        .then(() => toast.add({ type: 'success', title: 'TX ID copied to clipboard' }))
        .catch(() => toast.add({ type: 'error', title: 'Failed to copy TX ID' }));
}

const ROUTES = [
    '/admin/shared-ledger',
    '/bac-secretariat/shared-ledger',
    '/bac-chairman/shared-ledger',
    '/hope/shared-ledger',
];

function routeFor(pathname: string): string {
    return ROUTES.find((route) => pathname === route || pathname.startsWith(`${route}/`)) ?? ROUTES[0];
}

function ledgerValue(value: unknown): string {
    // oxlint-disable-next-line typescript/no-base-to-string -- Preserve the existing ledger diff display.
    return value === undefined ? '' : String(value);
}

function computeDiff(
    oldValues: Record<string, unknown>,
    newValues: Record<string, unknown>,
): Array<{ key: string; old: string; new: string }> {
    const diff: Array<{ key: string; old: string; new: string }> = [];
    const allKeys = new Set([...Object.keys(oldValues), ...Object.keys(newValues)]);

    for (const key of allKeys) {
        const oldVal = oldValues[key];
        const newVal = newValues[key];
        const oldStr = ledgerValue(oldVal);
        const newStr = ledgerValue(newVal);

        if (oldStr !== newStr) {
            diff.push({ key, old: oldStr, new: newStr });
        }
    }

    return diff;
}

function getPaginationPages(current: number, last: number): (number | string)[] {
    const pages: (number | string)[] = [];

    if (last <= 7) {
        for (let i = 1; i <= last; i++) pages.push(i);
        return pages;
    }

    pages.push(1);

    if (current > 3) pages.push('...');

    const start = Math.max(2, current - 1);
    const end = Math.min(last - 1, current + 1);

    for (let i = start; i <= end; i++) pages.push(i);

    if (current < last - 2) pages.push('...');

    pages.push(last);

    return pages;
}

export default function SharedLedger({
    entries,
    pagination,
    available_streams,
    available_nodes,
    stream_totals,
    default_node,
    selected_node: node,
    node_purge_state,
    filters,
    error,
}: SharedLedgerPageProps) {
    const page = usePage();
    const route = useMemo(() => routeFor(new URL(page.url, 'http://localhost').pathname), [page.url]);
    const [prNumber, setPrNumber] = useState(filters.pr_number ?? '');
    const stream = filters.stream || 'all';
    const nodesById = new Map(available_nodes.map((availableNode) => [availableNode.id, availableNode]));
    const orderedNodes = orderNodeIds([...nodesById.keys()]).flatMap((id) => nodesById.get(id) ?? []);
    const selectedNode = nodesById.get(node);
    const reachableNodes = available_nodes.filter((availableNode) => availableNode.status === 'reachable').length;
    const purgedNodes = available_nodes.filter((availableNode) => availableNode.status === 'purged').length;
    const unreachableNodes = available_nodes.filter((availableNode) => availableNode.status === 'unreachable').length;
    const [dateRange, setDateRange] = useState<DateRange | undefined>({
        from: filters.date_from ? parseISO(filters.date_from) : undefined,
        to: filters.date_to ? parseISO(filters.date_to) : undefined,
    });
    const [expandedRows, setExpandedRows] = useState<Set<string>>(new Set());
    const [isFiltering, setIsFiltering] = useState(false);

    const hasActiveFilters = Boolean(
        filters.pr_number ||
        stream !== 'all' ||
        filters.date_from ||
        filters.date_to ||
        filters.search ||
        node !== default_node,
    );

    const makeUrl = useCallback(
        (query: Record<string, string> = {}) => {
            const params = new URLSearchParams(query);
            return params.size ? `${route}?${params.toString()}` : route;
        },
        [route],
    );

    const buildQuery = useCallback(
        (overrides: Record<string, string | undefined> = {}) => {
            const query: Record<string, string> = {};
            const effectivePr = overrides.pr_number ?? (prNumber || undefined);
            const effectiveStream = overrides.stream ?? stream;
            const effectiveNode = overrides.node ?? node;
            const effectiveDateFrom =
                overrides.date_from ?? (dateRange?.from ? format(dateRange.from, 'yyyy-MM-dd') : undefined);
            const effectiveDateTo =
                overrides.date_to ?? (dateRange?.to ? format(dateRange.to, 'yyyy-MM-dd') : undefined);

            if (effectivePr) query.pr_number = effectivePr;
            if (effectiveStream !== 'all') query.stream = effectiveStream;
            if (effectiveNode !== default_node) query.node = effectiveNode;
            if (filters.search) query.search = filters.search;
            if (effectiveDateFrom) query.date_from = effectiveDateFrom;
            if (effectiveDateTo) query.date_to = effectiveDateTo;
            return query;
        },
        [dateRange, default_node, filters.search, node, prNumber, stream],
    );

    const navigateFilter = (query: Record<string, string>) => {
        setIsFiltering(true);
        router.visit(makeUrl(query), { preserveState: true, replace: true, onFinish: () => setIsFiltering(false) });
    };

    const navigateToPage = (targetPage: number) => {
        setIsFiltering(true);
        router.visit(makeUrl({ ...buildQuery(), page: String(targetPage) }), {
            preserveState: true,
            onFinish: () => setIsFiltering(false),
        });
    };

    const clearFilters = () => {
        setPrNumber('');
        setDateRange(undefined);
        setIsFiltering(true);
        router.visit(route, { preserveState: false, replace: true, onFinish: () => setIsFiltering(false) });
    };

    const nodeOptions = [
        ...(orderedNodes.length > 1 ? [{ value: 'all', label: 'All configured nodes' }] : []),
        ...available_nodes.map(({ id, name, status }) => ({
            value: id,
            label: status === 'not_checked' ? name : `${name} · ${NODE_STATUS_LABELS[status]}`,
        })),
    ];
    const streamOptions = [{ value: 'all', label: 'All streams' }, ...available_streams];
    if (!streamOptions.some((option) => option.value === stream)) {
        streamOptions.push({ value: stream, label: STREAM_CONFIG[stream]?.label ?? stream });
    }

    const handleExport = (entries: LedgerEntry[]) => {
        const headers = [
            'Timestamp',
            'Stream',
            'PR Number',
            'Action',
            'Summary',
            'Actor',
            'TX ID',
            'Procurement Title',
        ];
        const rows = entries.map((e) => [
            e.formatted_timestamp,
            e.stream_display,
            e.pr_number,
            e.action,
            e.summary,
            e.actor_address,
            e.txid,
            e.procurement_title ?? '',
        ]);

        const csv = [headers.join(','), ...rows.map((r) => r.map((v) => `"${v.replace(/"/g, '""')}"`).join(','))].join(
            '\n',
        );
        const blob = new Blob([csv], { type: 'text/csv' });
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = `shared-ledger-${format(new Date(), 'yyyy-MM-dd')}.csv`;
        a.click();
        URL.revokeObjectURL(url);
    };

    const toggleExpandedRow = (txid: string) => {
        setExpandedRows((previous) => {
            const next = new Set(previous);
            if (next.has(txid)) next.delete(txid);
            else next.add(txid);
            return next;
        });
    };

    return (
        <AppLayout breadcrumbs={[{ title: 'Shared Ledger', href: route }]}>
            <Head title="Shared Ledger" />
            <div className="from-background to-muted/20 flex h-full flex-1 flex-col gap-4 rounded-xl bg-linear-to-b p-4 sm:gap-6 sm:p-6">
                <HeroCard
                    icon={BookOpen}
                    title="Shared Ledger"
                    description="Every blockchain transaction, in order. This is the immutable, shared record of procurement activity across roles and procurements."
                >
                    <div className="mt-4 flex flex-wrap gap-4">
                        <div className="flex items-center gap-2 text-sm">
                            <Shield />
                            <span className="text-muted-foreground">
                                <strong className="text-foreground">{pagination.total.toLocaleString()}</strong> total
                                transactions
                            </span>
                        </div>
                        <div className="flex items-center gap-2 text-sm">
                            <Network />
                            <span className="text-muted-foreground">
                                <strong className="text-foreground">{available_nodes.length}</strong> configured{' '}
                                {available_nodes.length === 1 ? 'node' : 'nodes'}
                            </span>
                        </div>
                        {Object.entries(stream_totals).map(([name, count]) => {
                            const streamConfig = STREAM_CONFIG[name];
                            if (!streamConfig) return null;
                            const Icon = streamConfig.icon;
                            return (
                                <div key={name} className="flex items-center gap-2 text-sm">
                                    <Icon />
                                    <span className="text-muted-foreground">
                                        <strong className="text-foreground">{count.toLocaleString()}</strong>{' '}
                                        {streamConfig.label.toLowerCase()}
                                    </span>
                                </div>
                            );
                        })}
                    </div>
                </HeroCard>

                {error && (
                    <div className="bg-destructive/10 text-destructive rounded-md px-4 py-3 text-sm">{error}</div>
                )}
                {node_purge_state && (
                    <>
                        {node_purge_state.is_purged && node_purge_state.was_explicitly_purged && (
                            <div className="bg-muted/50 dark:bg-muted/20 rounded-lg border border-amber-200 px-4 py-3 text-sm dark:border-amber-800">
                                <p className="text-muted-foreground dark:text-muted-foreground flex items-center gap-2 font-medium">
                                    <AlertTriangle />
                                    This node has been purged — all stream subscriptions removed
                                </p>
                                <p className="text-muted-foreground dark:text-muted-foreground mt-1">
                                    Data on this node was wiped via <strong>unsubscribe(purge=true)</strong>. The
                                    blockchain data still exists on other nodes — use{' '}
                                    <strong>Recoverable Data → Resync</strong> to restore this node's local copy.
                                </p>
                                {node_purge_state.purge_reason && (
                                    <p className="text-muted-foreground dark:text-muted-foreground mt-1 text-xs">
                                        Reason: {node_purge_state.purge_reason}
                                    </p>
                                )}
                            </div>
                        )}
                        {node_purge_state.is_purged && !node_purge_state.was_explicitly_purged && (
                            <div className="rounded-lg border border-slate-200 bg-slate-50 px-4 py-3 text-sm dark:border-slate-800 dark:bg-slate-900/20">
                                <p className="flex items-center gap-2 font-medium text-slate-700 dark:text-slate-300">
                                    <Server />
                                    This node has no local blockchain data
                                </p>
                                <p className="mt-1 text-slate-600 dark:text-slate-400">
                                    This node is not subscribed to any procurement streams. It may have never been
                                    populated, or its subscriptions were removed without an on-chain record. Use{' '}
                                    <strong>Recoverable Data → Resync</strong> to subscribe and download the blockchain
                                    data.
                                </p>
                            </div>
                        )}
                        {node_purge_state.partially_purged && (
                            <div className="bg-muted/50 dark:bg-muted/20 rounded-lg border border-amber-200 px-4 py-3 text-sm dark:border-amber-800">
                                <p className="text-muted-foreground dark:text-muted-foreground flex items-center gap-2 font-medium">
                                    <AlertTriangle />
                                    Partially purged — {node_purge_state.unsubscribed_streams.length} stream(s)
                                    unsubscribed
                                </p>
                                <p className="text-muted-foreground dark:text-muted-foreground mt-1">
                                    Missing streams: {node_purge_state.unsubscribed_streams.join(', ')}
                                </p>
                            </div>
                        )}
                        {node_purge_state.connection_error && (
                            <Alert variant="destructive" className="px-4 py-3 text-sm">
                                <p className="flex items-center gap-2 font-medium">
                                    <ServerCrash />
                                    Unable to connect to this node
                                </p>
                                <p className="text-destructive mt-1">
                                    The blockchain node could not be reached. It may be temporarily offline or have a
                                    network configuration issue.
                                </p>
                                {node_purge_state.connection_error_message && (
                                    <p className="text-muted-foreground mt-1 text-xs">
                                        {node_purge_state.connection_error_message}
                                    </p>
                                )}
                            </Alert>
                        )}
                    </>
                )}
                <Card>
                    <CardHeader>
                        <CardTitle className="flex items-center gap-2 text-base">
                            <ArrowDownUp />
                            Filters
                        </CardTitle>
                    </CardHeader>
                    <CardContent>
                        <FieldGroup className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                            <Field>
                                <FieldLabel htmlFor="ledger-pr-number">PR number</FieldLabel>
                                <Input
                                    id="ledger-pr-number"
                                    type="text"
                                    placeholder="e.g. PR-2026-001"
                                    value={prNumber}
                                    onChange={(event) => setPrNumber(event.target.value)}
                                    onKeyDown={(event) => {
                                        if (event.key === 'Enter') navigateFilter(buildQuery());
                                    }}
                                />
                            </Field>
                            <Field>
                                <FieldLabel htmlFor="ledger-node">Ledger source</FieldLabel>
                                <Select
                                    items={nodeOptions}
                                    value={node}
                                    disabled={isFiltering || available_nodes.length <= 1}
                                    onValueChange={(value) => {
                                        if (value && value !== node) navigateFilter(buildQuery({ node: value }));
                                    }}
                                >
                                    <SelectTrigger id="ledger-node" className="w-full max-w-48">
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectGroup>
                                            <SelectLabel>Nodes</SelectLabel>
                                            {nodeOptions.map((item) => (
                                                <SelectItem key={item.value} value={item.value}>
                                                    {item.label}
                                                </SelectItem>
                                            ))}
                                        </SelectGroup>
                                    </SelectContent>
                                </Select>
                            </Field>
                            <Field>
                                <FieldLabel htmlFor="ledger-stream">Transaction stream</FieldLabel>
                                <Select
                                    items={streamOptions}
                                    value={stream}
                                    disabled={isFiltering}
                                    onValueChange={(value) => {
                                        if (value && value !== stream) navigateFilter(buildQuery({ stream: value }));
                                    }}
                                >
                                    <SelectTrigger id="ledger-stream" className="w-full max-w-48">
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectGroup>
                                            <SelectLabel>Streams</SelectLabel>
                                            {streamOptions.map((item) => (
                                                <SelectItem key={item.value} value={item.value}>
                                                    {item.label}
                                                </SelectItem>
                                            ))}
                                        </SelectGroup>
                                    </SelectContent>
                                </Select>
                            </Field>
                            <Field>
                                <FieldLabel htmlFor="ledger-date-range">Dates</FieldLabel>
                                <Popover>
                                    <PopoverTrigger
                                        render={
                                            <Button
                                                id="ledger-date-range"
                                                variant="outline"
                                                className={cn(
                                                    'w-full justify-start text-left font-normal',
                                                    !dateRange?.from && 'text-muted-foreground',
                                                )}
                                            />
                                        }
                                    >
                                        <CalendarIcon data-icon="inline-start" />
                                        {dateRange?.from ? (
                                            dateRange.to ? (
                                                <>
                                                    {format(dateRange.from, 'MMM d, yyyy')} -{' '}
                                                    {format(dateRange.to, 'MMM d, yyyy')}
                                                </>
                                            ) : (
                                                format(dateRange.from, 'MMM d, yyyy')
                                            )
                                        ) : (
                                            <span>Date range</span>
                                        )}
                                    </PopoverTrigger>
                                    <PopoverContent className="w-auto p-0" align="start">
                                        <Calendar
                                            autoFocus
                                            mode="range"
                                            defaultMonth={dateRange?.from}
                                            selected={dateRange}
                                            onSelect={setDateRange}
                                            numberOfMonths={2}
                                        />
                                    </PopoverContent>
                                </Popover>
                            </Field>
                        </FieldGroup>
                    </CardContent>
                    <CardFooter className="flex gap-2">
                        {hasActiveFilters && (
                            <Button variant="outline" onClick={clearFilters}>
                                <FilterX data-icon="inline-start" />
                                Clear
                            </Button>
                        )}
                        <div className="ml-auto">
                            <Button
                                variant="outline"
                                onClick={() => handleExport(entries)}
                                disabled={entries.length === 0}
                            >
                                <Download data-icon="inline-start" />
                                Export CSV
                            </Button>
                        </div>
                    </CardFooter>
                </Card>

                <div className="bg-primary/5 border-primary/20 rounded-lg border px-4 py-3 text-sm">
                    <p className="text-primary flex items-center gap-2 font-medium">
                        <Shield />
                        {selectedNode
                            ? `Viewing ${selectedNode.name} — this node's RPC view`
                            : `Combined ledger — ${reachableNodes} of ${available_nodes.length} configured nodes reachable`}
                    </p>
                    {node === 'all' && (purgedNodes > 0 || unreachableNodes > 0) && (
                        <p className="text-muted-foreground mt-1">
                            Nodes skipped:{' '}
                            {[
                                unreachableNodes > 0 && `${unreachableNodes} unreachable`,
                                purgedNodes > 0 && `${purgedNodes} purged`,
                            ]
                                .filter(Boolean)
                                .join(', ')}
                            .
                        </p>
                    )}
                    <p className="text-muted-foreground mt-1">
                        Expand a row to compare changed values and inspect its raw blockchain data. Each TX ID
                        identifies its on-chain record.
                    </p>
                </div>

                <Card>
                    <CardHeader>
                        <CardTitle className="flex items-center justify-between text-base">
                            <span>
                                {pagination.total.toLocaleString()} transaction{pagination.total !== 1 ? 's' : ''}
                            </span>
                            {hasActiveFilters && <Badge variant="secondary">Filtered</Badge>}
                        </CardTitle>
                    </CardHeader>
                    <CardContent className="p-0">
                        {isFiltering ? (
                            <div className="flex items-center justify-center py-16">
                                <Spinner className="h-8 w-8" />
                            </div>
                        ) : entries.length === 0 ? (
                            <Empty className="py-16">
                                <EmptyMedia>
                                    <BookOpen className="h-12 w-12" />
                                </EmptyMedia>
                                <EmptyHeader>
                                    <EmptyTitle>No transactions found</EmptyTitle>
                                    <EmptyDescription>
                                        {hasActiveFilters
                                            ? 'No entries match the current filters. Try adjusting your criteria.'
                                            : error
                                              ? 'Ledger entries could not be loaded from the selected source.'
                                              : 'The ledger is empty. Transactions will appear as procurement activity is recorded.'}
                                    </EmptyDescription>
                                </EmptyHeader>
                            </Empty>
                        ) : (
                            <Table>
                                <TableHeader>
                                    <TableRow>
                                        <TableHead className="w-8" />
                                        <TableHead>Timestamp</TableHead>
                                        <TableHead>Type</TableHead>
                                        <TableHead>PR Number</TableHead>
                                        <TableHead>Summary</TableHead>
                                        <TableHead>Actor</TableHead>
                                        <TableHead>TX ID</TableHead>
                                    </TableRow>
                                </TableHeader>
                                <TableBody>
                                    {entries.map((entry) => {
                                        const isExpanded = expandedRows.has(entry.txid);
                                        const streamCfg = getStreamConfig(entry.stream);
                                        const StreamIcon = streamCfg.icon;
                                        const isSystem = entry.pr_number === 'system';
                                        const hasChanges =
                                            Object.keys(entry.old_values).length > 0 ||
                                            Object.keys(entry.new_values).length > 0;
                                        const diff = hasChanges ? computeDiff(entry.old_values, entry.new_values) : [];

                                        return (
                                            <Fragment key={entry.txid}>
                                                <TableRow
                                                    className="hover:bg-muted/50 cursor-pointer"
                                                    onClick={() => toggleExpandedRow(entry.txid)}
                                                >
                                                    <TableCell>
                                                        <ChevronDown
                                                            className={cn(
                                                                'text-muted-foreground h-4 w-4 transition-transform',
                                                                isExpanded && 'rotate-180',
                                                            )}
                                                        />
                                                    </TableCell>
                                                    <TableCell className="text-muted-foreground text-xs whitespace-nowrap">
                                                        {entry.formatted_timestamp}
                                                    </TableCell>
                                                    <TableCell>
                                                        <Badge
                                                            variant={streamCfg.variant}
                                                            className="gap-1 font-normal whitespace-nowrap"
                                                        >
                                                            <StreamIcon />
                                                            {entry.stream_display}
                                                        </Badge>
                                                        {entry.action === 'deleted' && (
                                                            <Badge
                                                                variant="destructive"
                                                                className="gap-1 text-xs whitespace-nowrap"
                                                            >
                                                                <Trash2 />
                                                                Deleted
                                                            </Badge>
                                                        )}
                                                        {entry.action === 'restored' && (
                                                            <Badge
                                                                variant="default"
                                                                className="gap-1 whitespace-nowrap"
                                                            >
                                                                <RotateCcw />
                                                                Restored
                                                            </Badge>
                                                        )}
                                                        {entry.action === 'node_purged' && (
                                                            <Badge
                                                                variant="destructive"
                                                                className="gap-1 text-xs whitespace-nowrap"
                                                            >
                                                                <ServerCrash />
                                                                Node Purged
                                                            </Badge>
                                                        )}
                                                        {entry.action === 'node_resynced' && (
                                                            <Badge
                                                                variant="default"
                                                                className="gap-1 whitespace-nowrap"
                                                            >
                                                                <RotateCcw />
                                                                Node Resynced
                                                            </Badge>
                                                        )}
                                                    </TableCell>
                                                    <TableCell>
                                                        {isSystem ? (
                                                            <Badge variant="secondary" className="font-mono text-xs">
                                                                System
                                                            </Badge>
                                                        ) : (
                                                            <span className="font-mono text-xs font-medium">
                                                                {entry.pr_number}
                                                            </span>
                                                        )}
                                                    </TableCell>
                                                    <TableCell className="max-w-xs">
                                                        <div className="truncate text-sm" title={entry.summary}>
                                                            {entry.summary}
                                                        </div>
                                                        {entry.procurement_title && (
                                                            <div className="text-muted-foreground truncate text-xs">
                                                                {entry.procurement_title}
                                                            </div>
                                                        )}
                                                    </TableCell>
                                                    <TableCell className="font-mono text-xs">
                                                        {entry.actor_address ? (
                                                            `${entry.actor_address.substring(0, 10)}...`
                                                        ) : (
                                                            <span className="text-muted-foreground italic">—</span>
                                                        )}
                                                    </TableCell>
                                                    <TableCell>
                                                        <div className="flex items-center gap-1">
                                                            <span className="font-mono text-xs">
                                                                {entry.txid.substring(0, 8)}...
                                                            </span>
                                                            <Button
                                                                variant="ghost"
                                                                size="icon"
                                                                className="h-6 w-6"
                                                                onClick={(e) => {
                                                                    e.stopPropagation();
                                                                    copyTxid(entry.txid);
                                                                }}
                                                                title="Copy TX ID"
                                                            >
                                                                <ClipboardCopy />
                                                            </Button>
                                                        </div>
                                                    </TableCell>
                                                </TableRow>
                                                {isExpanded && (
                                                    <TableRow>
                                                        <TableCell colSpan={7} className="bg-muted/20 p-0">
                                                            <Collapsible open={isExpanded}>
                                                                <CollapsibleContent className="px-6 py-4">
                                                                    <div className="flex flex-col gap-4">
                                                                        {diff.length > 0 && (
                                                                            <div>
                                                                                <h4 className="mb-2 flex items-center gap-2 text-sm font-medium">
                                                                                    <ArrowDownUp />
                                                                                    Changes
                                                                                </h4>
                                                                                <div className="overflow-x-auto rounded-lg border">
                                                                                    <Table>
                                                                                        <TableHeader>
                                                                                            <TableRow>
                                                                                                <TableHead className="w-1/4">
                                                                                                    Field
                                                                                                </TableHead>
                                                                                                <TableHead className="w-1/3">
                                                                                                    Old Value
                                                                                                </TableHead>
                                                                                                <TableHead className="w-1/3">
                                                                                                    New Value
                                                                                                </TableHead>
                                                                                            </TableRow>
                                                                                        </TableHeader>
                                                                                        <TableBody>
                                                                                            {diff.map((d) => (
                                                                                                <TableRow key={d.key}>
                                                                                                    <TableCell className="font-mono text-xs font-medium">
                                                                                                        {d.key}
                                                                                                    </TableCell>
                                                                                                    <TableCell className="bg-destructive/5 font-mono text-xs break-all">
                                                                                                        {d.old || (
                                                                                                            <span className="text-muted-foreground italic">
                                                                                                                empty
                                                                                                            </span>
                                                                                                        )}
                                                                                                    </TableCell>
                                                                                                    <TableCell className="bg-primary/5 font-mono text-xs break-all">
                                                                                                        {d.new || (
                                                                                                            <span className="text-muted-foreground italic">
                                                                                                                empty
                                                                                                            </span>
                                                                                                        )}
                                                                                                    </TableCell>
                                                                                                </TableRow>
                                                                                            ))}
                                                                                        </TableBody>
                                                                                    </Table>
                                                                                </div>
                                                                            </div>
                                                                        )}

                                                                        {entry.original_txid && (
                                                                            <div className="flex items-center gap-2 text-sm">
                                                                                <ExternalLink />
                                                                                <span className="text-muted-foreground">
                                                                                    References original TX:
                                                                                </span>
                                                                                <code className="bg-muted rounded px-2 py-0.5 font-mono text-xs">
                                                                                    {entry.original_txid.substring(
                                                                                        0,
                                                                                        16,
                                                                                    )}
                                                                                    ...
                                                                                </code>
                                                                                <Button
                                                                                    variant="ghost"
                                                                                    size="icon"
                                                                                    className="h-6 w-6"
                                                                                    onClick={(e) => {
                                                                                        e.stopPropagation();
                                                                                        copyTxid(entry.original_txid!);
                                                                                    }}
                                                                                    title="Copy original TX ID"
                                                                                >
                                                                                    <ClipboardCopy />
                                                                                </Button>
                                                                            </div>
                                                                        )}

                                                                        <div>
                                                                            <div className="mb-2 flex items-center justify-between">
                                                                                <h4 className="text-sm font-medium">
                                                                                    Raw Blockchain Data
                                                                                </h4>
                                                                                <Badge
                                                                                    variant="outline"
                                                                                    className="font-mono text-xs"
                                                                                >
                                                                                    TX: {entry.txid}
                                                                                </Badge>
                                                                            </div>
                                                                            <pre className="bg-muted max-h-64 overflow-x-auto rounded-lg p-4 text-xs leading-relaxed">
                                                                                {JSON.stringify(
                                                                                    entry.raw_json,
                                                                                    null,
                                                                                    2,
                                                                                )}
                                                                            </pre>
                                                                        </div>
                                                                    </div>
                                                                </CollapsibleContent>
                                                            </Collapsible>
                                                        </TableCell>
                                                    </TableRow>
                                                )}
                                            </Fragment>
                                        );
                                    })}
                                </TableBody>
                            </Table>
                        )}
                    </CardContent>
                    {pagination.last_page > 1 && (
                        <CardFooter className="flex items-center justify-between pt-4">
                            <span className="text-muted-foreground text-sm">
                                Page {pagination.current_page} of {pagination.last_page}
                            </span>
                            <Pagination className="mx-0 w-auto">
                                <PaginationContent>
                                    <PaginationItem>
                                        <PaginationPrevious
                                            href={
                                                pagination.current_page > 1
                                                    ? makeUrl({
                                                          ...buildQuery(),
                                                          page: String(pagination.current_page - 1),
                                                      })
                                                    : undefined
                                            }
                                            onClick={(event) => {
                                                event.preventDefault();
                                                if (pagination.current_page > 1)
                                                    navigateToPage(pagination.current_page - 1);
                                            }}
                                            className={
                                                pagination.current_page <= 1 ? 'pointer-events-none opacity-50' : ''
                                            }
                                        />
                                    </PaginationItem>
                                    {getPaginationPages(pagination.current_page, pagination.last_page).map(
                                        (current, index) =>
                                            current === '...' ? (
                                                <PaginationItem key={`ellipsis-${index}`}>
                                                    <PaginationEllipsis />
                                                </PaginationItem>
                                            ) : (
                                                <PaginationItem key={current}>
                                                    <PaginationLink
                                                        isActive={pagination.current_page === current}
                                                        href={makeUrl({ ...buildQuery(), page: String(current) })}
                                                        onClick={(event) => {
                                                            event.preventDefault();
                                                            navigateToPage(Number(current));
                                                        }}
                                                    >
                                                        {current}
                                                    </PaginationLink>
                                                </PaginationItem>
                                            ),
                                    )}
                                    <PaginationItem>
                                        <PaginationNext
                                            href={
                                                pagination.current_page < pagination.last_page
                                                    ? makeUrl({
                                                          ...buildQuery(),
                                                          page: String(pagination.current_page + 1),
                                                      })
                                                    : undefined
                                            }
                                            onClick={(event) => {
                                                event.preventDefault();
                                                if (pagination.current_page < pagination.last_page)
                                                    navigateToPage(pagination.current_page + 1);
                                            }}
                                            className={
                                                pagination.current_page >= pagination.last_page
                                                    ? 'pointer-events-none opacity-50'
                                                    : ''
                                            }
                                        />
                                    </PaginationItem>
                                </PaginationContent>
                            </Pagination>
                        </CardFooter>
                    )}
                </Card>
            </div>
        </AppLayout>
    );
}
