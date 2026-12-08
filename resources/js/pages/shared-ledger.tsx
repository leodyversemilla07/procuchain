import { HeroCard } from '@/components/hero-card';
import { LedgerEntryRow, LedgerFilterBar, PurgeWarnings, STREAM_CONFIG } from '@/components/shared-ledger';
import { getPaginationPages } from '@/components/shared-ledger/utils';
import { Badge } from '@/components/ui/badge';
import { Card, CardContent, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import {
    Pagination,
    PaginationContent,
    PaginationEllipsis,
    PaginationItem,
    PaginationLink,
    PaginationNext,
    PaginationPrevious,
} from '@/components/ui/pagination';
import { Spinner } from '@/components/ui/spinner';
import { Table, TableBody, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AppLayout from '@/layouts/app-layout';
import { orderNodeIds } from '@/lib/network-topology';
import type { LedgerEntry, LedgerFilters, LedgerPagination, NodeOption, StreamOption } from '@/types/blockchain';
import { Head, router, usePage } from '@inertiajs/react';
import { format, parseISO } from 'date-fns';
import { BookOpen, Network, Shield } from 'lucide-react';
import { useCallback, useMemo, useState } from 'react';
import { type DateRange } from 'react-day-picker';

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

const ROUTES = [
    '/admin/shared-ledger',
    '/bac-secretariat/shared-ledger',
    '/bac-chairman/shared-ledger',
    '/hope/shared-ledger',
];

function routeFor(pathname: string): string {
    return ROUTES.find((route) => pathname === route || pathname.startsWith(`${route}/`)) ?? ROUTES[0];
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
                <PurgeWarnings purgeState={node_purge_state} />
                <LedgerFilterBar
                    prNumber={prNumber}
                    setPrNumber={setPrNumber}
                    stream={stream}
                    node={node}
                    dateRange={dateRange}
                    setDateRange={setDateRange}
                    available_streams={available_streams}
                    available_nodes={orderedNodes}
                    entries={entries}
                    buildQuery={buildQuery}
                    navigate={navigateFilter}
                    isFiltering={isFiltering}
                    hasActiveFilters={hasActiveFilters}
                    clearFilters={clearFilters}
                />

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
                                    {entries.map((entry) => (
                                        <LedgerEntryRow
                                            key={entry.txid}
                                            entry={entry}
                                            isExpanded={expandedRows.has(entry.txid)}
                                            onToggle={(txid) =>
                                                setExpandedRows((previous) => {
                                                    const next = new Set(previous);
                                                    if (next.has(txid)) next.delete(txid);
                                                    else next.add(txid);
                                                    return next;
                                                })
                                            }
                                        />
                                    ))}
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
