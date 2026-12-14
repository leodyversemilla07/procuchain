import { ErrorState } from '@/components/error-state';
import { HeroCard } from '@/components/hero-card';
import { PreBidConferenceDialog } from '@/components/pre-bid-conference-dialog';
import { PreProcurementDialog } from '@/components/pre-procurement-conference-dialog';
import { SupplementalBidBulletinDialog } from '@/components/supplemental-bid-bulletin-dialog';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader } from '@/components/ui/card';
import { Checkbox } from '@/components/ui/checkbox';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import {
    Pagination,
    PaginationContent,
    PaginationItem,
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
import { Spinner } from '@/components/ui/spinner';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { getStatusBadgeStyle } from '@/constants/procurement-badges';
import { useProcurementList } from '@/hooks/use-procurement-list';
import AppLayout from '@/layouts/app-layout';
import { exportProcurementsToCSV } from '@/lib/csv';
import type { ProcurementListItem, SharedData, Status } from '@/types';
import { getProcurementListBreadcrumbs } from '@/utils/breadcrumbs';
import {
    procurementArchiveUrl,
    procurementInitiationUrl,
    procurementListUrl,
    procurementShowUrl,
    procurementVerificationUrl,
} from '@/utils/procurement-urls';
import { Head, Link, router, usePage } from '@inertiajs/react';
import {
    flexRender,
    getCoreRowModel,
    useReactTable,
    type ColumnDef,
    type RowSelectionState,
} from '@tanstack/react-table';
import { cn } from 'cn';
import {
    ArrowDownIcon,
    ArrowUpDown,
    ArrowUpIcon,
    CalendarIcon,
    Copy,
    Download,
    Eye,
    FileIcon,
    FileText,
    Inbox,
    MoreHorizontal,
    Plus,
    RefreshCw,
    Search,
    ShieldCheck,
    UploadCloud,
} from 'lucide-react';
import { useCallback, useEffect, useRef, useState } from 'react';
import { toast } from '@/components/ui/toast';

interface PaginationMeta {
    total: number;
    page: number;
    per_page: number;
}

interface ProcurementFilters {
    search?: string | null;
    status?: string | null;
    stage?: string | null;
    sort?: SortField;
    direction?: SortDirection;
}

interface ShowProps {
    procurements: ProcurementListItem[];
    pagination?: PaginationMeta;
    stageOptions?: Record<string, string>;
    filters?: ProcurementFilters;
    summary: { in_progress: number; completed: number; documents: number };
    isArchived?: boolean;
    total?: number;
    error?: string;
}

interface FilterOverrides {
    search?: string;
    stage?: string;
    status?: string;
    sort?: SortField;
    direction?: SortDirection;
    page?: number;
    per_page?: number;
    archived?: boolean;
}

const FALLBACK_STAGE_OPTIONS = [
    { label: 'All Stages', value: 'all' },
    { label: 'Procurement Initiation', value: 'procurement_initiation' },
    { label: 'Pre-Procurement Conference', value: 'pre_procurement_conference' },
    { label: 'Bidding Documents', value: 'bidding_documents' },
    { label: 'Pre-Bid Conference', value: 'pre_bid_conference' },
    { label: 'Supplemental Bid Bulletin', value: 'supplemental_bid_bulletin' },
    { label: 'Bid Opening', value: 'bid_opening' },
    { label: 'Bid Evaluation', value: 'bid_evaluation' },
    { label: 'Post-Qualification', value: 'post_qualification' },
    { label: 'BAC Resolution', value: 'bac_resolution' },
    { label: 'Notice of Award', value: 'notice_of_award' },
    { label: 'Performance Bond, Contract and PO', value: 'performance_bond_contract_and_po' },
    { label: 'Notice to Proceed', value: 'notice_to_proceed' },
    { label: 'Monitoring', value: 'monitoring' },
    { label: 'Completion', value: 'completion' },
    { label: 'Completed', value: 'completed' },
];

const LIST_PROPS = ['procurements', 'pagination', 'filters', 'summary', 'isArchived'];

const SORT_OPTIONS = [
    { value: 'last_updated', label: 'Last updated' },
    { value: 'title', label: 'Procurement title' },
    { value: 'id', label: 'PR number' },
    { value: 'stage', label: 'Stage' },
    { value: 'current_status', label: 'Status' },
    { value: 'document_count', label: 'Documents' },
    { value: 'procurement_mode', label: 'Mode' },
] as const;

type SortField = (typeof SORT_OPTIONS)[number]['value'];
type SortDirection = 'asc' | 'desc';

const PAGE_SIZE_ITEMS = [
    ...[10, 25, 50, 100, 250].map((size) => ({ value: String(size), label: String(size) })),
    { value: '9999', label: 'All' },
];

function formatLabel(value: string) {
    return value
        .split('_')
        .map((word) => word.charAt(0).toUpperCase() + word.slice(1).toLowerCase())
        .join(' ');
}

function formatDate(date: string) {
    const timestamp = new Date(date);
    return Number.isNaN(timestamp.getTime())
        ? date
        : timestamp.toLocaleDateString('en-US', { month: 'short', day: 'numeric', year: 'numeric' });
}

function formatTimeAgo(date: Date) {
    const seconds = Math.floor((Date.now() - date.getTime()) / 1000);
    if (seconds < 10) return 'just now';
    if (seconds < 60) return `${seconds}s ago`;
    const minutes = Math.floor(seconds / 60);
    if (minutes < 60) return `${minutes}m ago`;
    const hours = Math.floor(minutes / 60);
    if (hours < 24) return `${hours}h ago`;

    return date.toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' });
}

export default function ProcurementsList({
    procurements: initialProcurements,
    pagination,
    stageOptions,
    filters,
    summary,
    isArchived = false,
    total = 0,
    error: initialError,
}: ShowProps) {
    const { auth } = usePage<SharedData>().props;
    const userRole = auth?.role || auth?.user?.role || 'guest';
    const breadcrumbs = getProcurementListBreadcrumbs(userRole);
    const listUrl = procurementListUrl(userRole);

    const [searchValue, setSearchValue] = useState(filters?.search ?? '');
    const [stageFilter, setStageFilter] = useState(filters?.stage ?? 'all');
    const [pageIndex, setPageIndex] = useState((pagination?.page ?? 1) - 1);
    const [pageSize, setPageSize] = useState(pagination?.per_page ?? 10);
    const [lastRefreshed, setLastRefreshed] = useState<Date | null>(null);
    const [isRefreshing, setIsRefreshing] = useState(false);
    const sort = filters?.sort ?? 'last_updated';
    const direction = filters?.direction ?? 'desc';
    const [rowSelection, setRowSelection] = useState<RowSelectionState>({});
    const [archiveChange, setArchiveChange] = useState<{ procurement: ProcurementListItem; restore: boolean } | null>(
        null,
    );
    const appliedSearch = filters?.search?.trim() ?? '';
    const statusFilter = filters?.status ?? 'all';
    const currentFilters = useRef({ searchValue, stageFilter, statusFilter, sort, direction, pageSize, isArchived });
    currentFilters.current = { searchValue, stageFilter, statusFilter, sort, direction, pageSize, isArchived };

    const {
        procurements,
        error,
        preProcurementDialogOpen,
        preBidConferenceDialogOpen,
        supplementalBidBulletinDialogOpen,
        selectedProcurement,
        setPreProcurementDialogOpen,
        setPreBidConferenceDialogOpen,
        setSupplementalBidBulletinDialogOpen,
        handleOpenPreProcurementDialog,
        handleOpenPreBidDialog,
        handleOpenSupplementalBidBulletinDialog,
    } = useProcurementList({ initialProcurements, initialError });

    useEffect(() => {
        if (!pagination) return;
        setPageIndex((pagination.page ?? 1) - 1);
        setPageSize(pagination.per_page ?? 10);
    }, [pagination?.page, pagination?.per_page]);

    useEffect(() => {
        setSearchValue(filters?.search ?? '');
        setStageFilter(filters?.stage ?? 'all');
    }, [filters?.search, filters?.stage]);

    const navigate = useCallback(
        (overrides: FilterOverrides = {}) => {
            const current = currentFilters.current;
            const query: Record<string, string> = {
                page: String(overrides.page ?? 1),
                per_page: String(overrides.per_page ?? current.pageSize),
            };
            const search = (overrides.search ?? current.searchValue).trim();
            const stage = overrides.stage ?? current.stageFilter;
            const status = overrides.status ?? current.statusFilter;
            const sort = overrides.sort ?? current.sort;
            const direction = overrides.direction ?? current.direction;
            const archived = overrides.archived ?? current.isArchived;

            if (search) query.search = search;
            if (stage && stage !== 'all') query.stage = stage;
            if (status && status !== 'all') query.status = status;
            if (sort !== 'last_updated') query.sort = sort;
            if (direction !== 'desc') query.direction = direction;
            if (archived) query.archived = '1';

            router.get(listUrl, query, {
                replace: true,
                preserveScroll: true,
                preserveState: true,
                only: LIST_PROPS,
            });
        },
        [listUrl],
    );

    useEffect(() => {
        if (searchValue.trim() === appliedSearch) return;
        const timeout = setTimeout(() => navigate({ search: searchValue, page: 1 }), 500);
        return () => clearTimeout(timeout);
    }, [appliedSearch, searchValue, navigate]);

    const clearFilters = () => navigate({ search: '', stage: 'all', status: 'all' });

    const handleStageChange = (value: string) => {
        if (value === stageFilter) return;
        setStageFilter(value);
        navigate({ stage: value, page: 1 });
    };

    const handleArchivedChange = (archived: boolean) => {
        if (archived === isArchived) return;
        navigate({ archived, page: 1 });
    };

    const handlePageNavigate = (nextPageIndex: number) => {
        navigate({ page: nextPageIndex + 1, per_page: pageSize });
    };

    const handlePageSizeChange = (nextPageSize: number) => {
        setPageSize(nextPageSize);
        navigate({ per_page: nextPageSize, page: 1 });
    };

    const handleRefresh = useCallback(() => {
        setIsRefreshing(true);
        router.reload({
            only: LIST_PROPS,
            onSuccess: () => {
                setLastRefreshed(new Date());
                toast.add({ type: 'success', title: 'Procurement data refreshed' });
            },
            onError: () => toast.add({ type: 'error', title: 'Failed to refresh procurement data' }),
            onFinish: () => setIsRefreshing(false),
        });
    }, []);

    const reloadAfterDialog = useCallback(() => {
        router.reload({ only: LIST_PROPS });
    }, []);

    const stageFilterOptions = stageOptions
        ? [
              { label: 'All Stages', value: 'all' },
              ...Object.entries(stageOptions).map(([value, label]) => ({ label, value })),
          ]
        : FALLBACK_STAGE_OPTIONS;

    const columns: ColumnDef<ProcurementListItem>[] = [
        {
            id: 'select',
            meta: { className: 'w-10' },
            enableSorting: false,
            header: ({ table }) => (
                <div className="flex min-w-6 items-center justify-center">
                    <Checkbox
                        checked={table.getIsAllPageRowsSelected()}
                        indeterminate={!table.getIsAllPageRowsSelected() && table.getIsSomePageRowsSelected()}
                        onCheckedChange={(checked) => table.toggleAllPageRowsSelected(checked)}
                        aria-label="Select all"
                    />
                </div>
            ),
            cell: ({ row }) => (
                <div className="flex min-w-6 items-center justify-center">
                    <Checkbox
                        checked={row.getIsSelected()}
                        onCheckedChange={(checked) => row.toggleSelected(checked)}
                        aria-label={`Select procurement ${row.original.id}`}
                    />
                </div>
            ),
        },
        {
            accessorKey: 'title',
            header: 'Procurement',
            cell: ({ row: { original: procurement } }) => (
                <div className="flex min-w-0 flex-col gap-1.5">
                    <Link
                        href={procurementShowUrl(userRole, procurement.id)}
                        className="text-foreground hover:text-primary line-clamp-2 font-medium wrap-break-word whitespace-normal hover:underline"
                        prefetch="hover"
                        cacheFor="5m"
                        title={procurement.title}
                    >
                        {procurement.title}
                    </Link>
                    <div className="text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-0.5 text-xs whitespace-normal">
                        <span className="font-mono">{procurement.id}</span>
                        {procurement.procurement_mode_label && <span>{procurement.procurement_mode_label}</span>}
                    </div>
                </div>
            ),
        },
        {
            accessorKey: 'stage',
            header: 'Stage',
            meta: { className: 'w-1/6' },
        },
        {
            accessorKey: 'current_status',
            header: 'Status',
            meta: { className: 'w-1/5' },
        },
        {
            accessorKey: 'document_count',
            header: 'Docs',
            meta: { className: 'w-17' },
            cell: ({
                row: {
                    original: { document_count: count },
                },
            }) => (
                <span
                    className="text-muted-foreground flex items-center gap-1.5 tabular-nums"
                    aria-label={`${count} ${count === 1 ? 'document' : 'documents'}`}
                >
                    <FileIcon className="size-3.5" aria-hidden="true" />
                    {count}
                </span>
            ),
        },
        {
            accessorKey: 'last_updated',
            header: 'Updated',
            meta: { className: 'w-30' },
            cell: ({
                row: {
                    original: { last_updated: date },
                },
            }) => (
                <time dateTime={date} className="text-muted-foreground text-xs">
                    {formatDate(date)}
                </time>
            ),
        },
        {
            id: 'actions',
            meta: { className: 'w-12' },
            enableSorting: false,
            cell: ({ row: { original: procurement } }) => {
                const canManage = userRole === 'bac_secretariat';
                const canArchive = userRole === 'admin' || canManage;
                const archived = procurement.is_archived ?? isArchived;
                const decision =
                    canManage && procurement.blockchain_write_status === 'done'
                        ? [
                              {
                                  stage: 'pre_procurement_conference',
                                  status: 'procurement_submitted',
                                  label: 'Record pre-procurement decision',
                                  open: handleOpenPreProcurementDialog,
                              },
                              {
                                  stage: 'pre_bid_conference',
                                  status: 'bidding_documents_published',
                                  label: 'Record pre-bid decision',
                                  open: handleOpenPreBidDialog,
                              },
                              {
                                  stage: 'supplemental_bid_bulletin',
                                  status: 'pre_bid_conference_completed',
                                  label: 'Record bulletin decision',
                                  open: handleOpenSupplementalBidBulletinDialog,
                              },
                          ].find(
                              ({ stage, status }) =>
                                  procurement.stage === stage && procurement.current_status === status,
                          )
                        : undefined;

                return (
                    <div className="flex justify-end">
                        <DropdownMenu>
                            <DropdownMenuTrigger
                                render={
                                    <Button
                                        variant="ghost"
                                        size="icon"
                                        aria-label={`Open actions for ${procurement.id}`}
                                    />
                                }
                            >
                                <MoreHorizontal aria-hidden="true" />
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align="end" className="w-60">
                                <DropdownMenuGroup>
                                    <DropdownMenuLabel>Actions</DropdownMenuLabel>
                                    <DropdownMenuItem
                                        onClick={async () => {
                                            try {
                                                await navigator.clipboard.writeText(procurement.id);
                                                toast.add({ type: 'success', title: 'Procurement ID copied' });
                                            } catch {
                                                toast.add({ type: 'error', title: 'Failed to copy ID' });
                                            }
                                        }}
                                    >
                                        <Copy />
                                        Copy procurement ID
                                    </DropdownMenuItem>
                                    <DropdownMenuItem
                                        onClick={() => router.visit(procurementShowUrl(userRole, procurement.id))}
                                    >
                                        <Eye />
                                        View details
                                    </DropdownMenuItem>
                                    <DropdownMenuItem
                                        onClick={() => router.visit(procurementVerificationUrl(procurement.id))}
                                    >
                                        <ShieldCheck />
                                        Verify integrity
                                    </DropdownMenuItem>
                                    {(procurement.workflow_actions ?? []).map(
                                        ({ type, label, href }) =>
                                            href && (
                                                <DropdownMenuItem
                                                    key={`${type}-${label}`}
                                                    onClick={() => router.visit(href)}
                                                >
                                                    <UploadCloud />
                                                    {label}
                                                </DropdownMenuItem>
                                            ),
                                    )}
                                    {decision && (
                                        <DropdownMenuItem onClick={() => decision.open(procurement)}>
                                            <UploadCloud />
                                            {decision.label}
                                        </DropdownMenuItem>
                                    )}
                                </DropdownMenuGroup>
                                {canArchive && (archived || procurement.stage === 'completed') && (
                                    <>
                                        <DropdownMenuSeparator />
                                        <DropdownMenuGroup>
                                            <DropdownMenuItem
                                                variant={archived ? 'default' : 'destructive'}
                                                onClick={() => setArchiveChange({ procurement, restore: archived })}
                                            >
                                                {archived ? 'Restore procurement' : 'Archive procurement'}
                                            </DropdownMenuItem>
                                        </DropdownMenuGroup>
                                    </>
                                )}
                            </DropdownMenuContent>
                        </DropdownMenu>
                    </div>
                );
            },
        },
    ];

    const table = useReactTable({
        data: procurements,
        columns,
        getRowId: (procurement) => procurement.id,
        getCoreRowModel: getCoreRowModel(),
        onRowSelectionChange: setRowSelection,
        state: { rowSelection },
        manualSorting: true,
        manualPagination: true,
    });

    const rows = table.getRowModel().rows;
    const selectedRows = table.getSelectedRowModel().rows.map((row) => row.original);
    const matchingTotal = pagination?.total ?? total;
    const rangeStart = pageIndex * pageSize + 1;
    const rangeEnd = Math.min(rangeStart + rows.length - 1, matchingTotal);
    const canGoPrevious = pageIndex > 0;
    const canGoNext = rangeEnd < matchingTotal;
    const hasFilters = Boolean(appliedSearch || (filters?.stage && filters.stage !== 'all') || statusFilter !== 'all');
    const emptyTitle = hasFilters
        ? 'No procurements match your search'
        : isArchived
          ? 'No archived procurements'
          : 'No procurements available yet';
    const emptyDescription = hasFilters
        ? 'Clear the filters or try another search.'
        : isArchived
          ? 'Archived procurements will appear here. Your current procurements are in the active list.'
          : userRole === 'bac_secretariat'
            ? 'Create your first procurement record to start tracking its progress.'
            : 'Once procurements are created, they will appear here with full stage tracking.';

    return (
        <AppLayout breadcrumbs={breadcrumbs}>
            <Head title="Procurement List" />
            <div className="@container/list flex min-w-0 flex-1 flex-col gap-3 p-4 sm:gap-4 sm:p-6">
                <HeroCard
                    icon={FileText}
                    title="Procurement List"
                    description={isArchived ? 'Browse archived procurements.' : 'Find and track active procurements.'}
                    actions={
                        !isArchived &&
                        auth?.can?.manageProcurement && (
                            <Button nativeButton={false} size="sm" render={<Link href={procurementInitiationUrl()} />}>
                                <Plus data-icon="inline-start" />
                                New Procurement
                            </Button>
                        )
                    }
                />

                {error ? (
                    <ErrorState
                        title="Unable to load procurements"
                        description={error}
                        tone="destructive"
                        retryLabel="Try again"
                        onRetry={() => router.reload()}
                        className="py-10"
                    />
                ) : (
                    <>
                        <Card className="min-w-0 gap-0">
                            <CardHeader className="flex flex-col gap-3 pb-3">
                                <div className="flex min-w-0 items-center gap-2">
                                    <div className="relative min-w-0 flex-1">
                                        <Search
                                            className="text-muted-foreground pointer-events-none absolute inset-s-3 top-1/2 size-4 -translate-y-1/2"
                                            aria-hidden="true"
                                        />
                                        <Input
                                            id="procurement-search"
                                            name="search"
                                            type="search"
                                            aria-label="Search procurements"
                                            placeholder="Search title or PR number"
                                            value={searchValue}
                                            onChange={(event) => setSearchValue(event.target.value)}
                                            className="h-9 ps-9"
                                            autoComplete="off"
                                        />
                                    </div>
                                    <Button
                                        variant="outline"
                                        size="icon"
                                        className="shrink-0"
                                        onClick={handleRefresh}
                                        disabled={isRefreshing}
                                        aria-label={isRefreshing ? 'Refreshing data' : 'Refresh procurement data'}
                                    >
                                        {isRefreshing ? <Spinner /> : <RefreshCw aria-hidden="true" />}
                                    </Button>
                                </div>
                                <div className="flex flex-wrap items-center justify-between gap-2">
                                    <div className="flex w-full min-w-0 items-center gap-2 @2xl/list:w-auto @2xl/list:flex-1">
                                        <div
                                            className="bg-muted/50 flex items-center rounded-lg border p-0.5"
                                            role="group"
                                            aria-label="Procurement list status"
                                        >
                                            <Button
                                                variant="ghost"
                                                size="sm"
                                                aria-pressed={!isArchived}
                                                onClick={() => handleArchivedChange(false)}
                                                className={cn(!isArchived && 'bg-background shadow-sm')}
                                            >
                                                Active
                                            </Button>
                                            <Button
                                                variant="ghost"
                                                size="sm"
                                                aria-pressed={isArchived}
                                                onClick={() => handleArchivedChange(true)}
                                                className={cn(isArchived && 'bg-background shadow-sm')}
                                            >
                                                Archived
                                            </Button>
                                        </div>
                                        <Select
                                            items={stageFilterOptions}
                                            value={stageFilter}
                                            onValueChange={(value) => {
                                                if (value !== null) handleStageChange(value);
                                            }}
                                        >
                                            <SelectTrigger
                                                className="min-w-0 max-w-48 flex-1"
                                                aria-label="Filter by stage"
                                            >
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent>
                                                <SelectGroup>
                                                    <SelectLabel>Workflow stage</SelectLabel>
                                                    {stageFilterOptions.map(({ value, label }) => (
                                                        <SelectItem key={value} value={value}>
                                                            {label}
                                                        </SelectItem>
                                                    ))}
                                                </SelectGroup>
                                            </SelectContent>
                                        </Select>
                                    </div>
                                    <div className="flex min-w-0 items-center gap-1.5">
                                        <span className="text-muted-foreground text-xs">Sort by</span>
                                        <Select
                                            items={SORT_OPTIONS}
                                            value={sort}
                                            onValueChange={(value) => {
                                                const option = SORT_OPTIONS.find(({ value: field }) => field === value);
                                                if (option && option.value !== sort)
                                                    navigate({
                                                        sort: option.value,
                                                        direction: option.value === 'last_updated' ? 'desc' : 'asc',
                                                    });
                                            }}
                                        >
                                            <SelectTrigger className="max-w-48" aria-label="Sort procurements">
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent>
                                                <SelectGroup>
                                                    <SelectLabel>Sort by</SelectLabel>
                                                    {SORT_OPTIONS.map(({ value, label }) => (
                                                        <SelectItem key={value} value={value}>
                                                            {label}
                                                        </SelectItem>
                                                    ))}
                                                </SelectGroup>
                                            </SelectContent>
                                        </Select>
                                        <Button
                                            variant="outline"
                                            size="icon-sm"
                                            aria-label={
                                                direction === 'asc'
                                                    ? 'Ascending. Sort descending'
                                                    : 'Descending. Sort ascending'
                                            }
                                            onClick={() =>
                                                navigate({ direction: direction === 'asc' ? 'desc' : 'asc' })
                                            }
                                        >
                                            {direction === 'asc' ? (
                                                <ArrowUpIcon aria-hidden="true" />
                                            ) : (
                                                <ArrowDownIcon aria-hidden="true" />
                                            )}
                                        </Button>
                                    </div>
                                </div>
                            </CardHeader>
                            <CardContent className="flex flex-wrap items-center justify-between gap-x-4 gap-y-1 border-t pt-2.5 text-sm">
                                <p aria-live="polite" className="font-medium tabular-nums">
                                    {rows.length > 0
                                        ? `Showing ${rangeStart}–${rangeEnd} of ${matchingTotal}`
                                        : '0 procurements'}
                                </p>
                                {rows.length > 0 && (
                                    <p
                                        className="text-muted-foreground flex flex-wrap gap-x-3 gap-y-1 text-xs tabular-nums"
                                        aria-label="Filtered totals"
                                    >
                                        {!isArchived && <span>{summary.in_progress} in progress</span>}
                                        <span>{summary.completed} completed</span>
                                        <span>{summary.documents} documents</span>
                                    </p>
                                )}
                                {hasFilters && rows.length > 0 && (
                                    <Button variant="ghost" size="sm" onClick={clearFilters}>
                                        Clear filters
                                    </Button>
                                )}
                                {lastRefreshed && (
                                    <span className="text-muted-foreground text-xs" role="status">
                                        Refreshed {formatTimeAgo(lastRefreshed)}
                                    </span>
                                )}
                            </CardContent>
                            {selectedRows.length > 0 && (
                                <CardContent className="bg-muted/30 mt-2 flex flex-wrap items-center justify-between gap-2 border-y py-2">
                                    <Badge variant="secondary">
                                        {selectedRows.length} {selectedRows.length === 1 ? 'row' : 'rows'} selected
                                    </Badge>
                                    <Button
                                        size="sm"
                                        variant="outline"
                                        onClick={() => exportProcurementsToCSV(selectedRows)}
                                    >
                                        <Download data-icon="inline-start" />
                                        Export to CSV
                                    </Button>
                                </CardContent>
                            )}
                            {rows.length === 0 ? (
                                <CardContent className="mt-2 border-t">
                                    <Empty className="p-6">
                                        <EmptyHeader>
                                            <EmptyMedia variant="icon">
                                                <Inbox />
                                            </EmptyMedia>
                                            <EmptyTitle>{emptyTitle}</EmptyTitle>
                                            <EmptyDescription>{emptyDescription}</EmptyDescription>
                                        </EmptyHeader>
                                        {(hasFilters || isArchived) && (
                                            <EmptyContent>
                                                {hasFilters ? (
                                                    <Button variant="outline" size="sm" onClick={clearFilters}>
                                                        Clear filters
                                                    </Button>
                                                ) : (
                                                    <Button
                                                        variant="outline"
                                                        size="sm"
                                                        onClick={() => handleArchivedChange(false)}
                                                    >
                                                        View active procurements
                                                    </Button>
                                                )}
                                            </EmptyContent>
                                        )}
                                    </Empty>
                                </CardContent>
                            ) : (
                                <CardContent className="mt-2 hidden min-w-0 border-t px-0 @4xl/list:block">
                                    <Table className="table-fixed" aria-label="Procurements table">
                                        <TableHeader>
                                            {table.getHeaderGroups().map((group) => (
                                                <TableRow key={group.id}>
                                                    {group.headers.map((header) => {
                                                        const field = SORT_OPTIONS.find(
                                                            ({ value }) => value === header.column.id,
                                                        )?.value;
                                                        const sorted = sort === field ? direction : undefined;
                                                        const label = header.column.columnDef.header;
                                                        const SortIcon =
                                                            sorted === 'asc'
                                                                ? ArrowUpIcon
                                                                : sorted === 'desc'
                                                                  ? ArrowDownIcon
                                                                  : ArrowUpDown;
                                                        const meta = header.column.columnDef.meta as
                                                            | { className?: string }
                                                            | undefined;
                                                        return (
                                                            <TableHead
                                                                key={header.id}
                                                                className={meta?.className}
                                                                aria-sort={
                                                                    sorted === 'asc'
                                                                        ? 'ascending'
                                                                        : sorted === 'desc'
                                                                          ? 'descending'
                                                                          : undefined
                                                                }
                                                            >
                                                                {field && typeof label === 'string' ? (
                                                                    <Button
                                                                        variant="ghost"
                                                                        size="sm"
                                                                        className="max-w-full px-0"
                                                                        aria-label={`Sort by ${label}`}
                                                                        onClick={() =>
                                                                            navigate({
                                                                                sort: field,
                                                                                direction:
                                                                                    sorted === 'asc' ||
                                                                                    (!sorted &&
                                                                                        field === 'last_updated')
                                                                                        ? 'desc'
                                                                                        : 'asc',
                                                                            })
                                                                        }
                                                                    >
                                                                        {label}
                                                                        <SortIcon
                                                                            data-icon="inline-end"
                                                                            aria-hidden="true"
                                                                        />
                                                                    </Button>
                                                                ) : (
                                                                    flexRender(label, header.getContext())
                                                                )}
                                                            </TableHead>
                                                        );
                                                    })}
                                                </TableRow>
                                            ))}
                                        </TableHeader>
                                        <TableBody>
                                            {rows.map((row) => (
                                                <TableRow
                                                    key={row.id}
                                                    data-state={row.getIsSelected() ? 'selected' : undefined}
                                                >
                                                    {row.getVisibleCells().map((cell) => {
                                                        const id = cell.column.id;
                                                        const procurement = row.original;
                                                        return (
                                                            <TableCell key={cell.id} className="py-3">
                                                                {id === 'stage' ? (
                                                                    <span className="block text-sm wrap-break-word whitespace-normal">
                                                                        {stageOptions?.[procurement.stage] ??
                                                                            formatLabel(procurement.stage)}
                                                                    </span>
                                                                ) : id === 'current_status' ? (
                                                                    <Badge
                                                                        variant="outline"
                                                                        className={cn(
                                                                            'h-auto max-w-full py-0.5 wrap-break-word whitespace-normal',
                                                                            getStatusBadgeStyle(
                                                                                procurement.current_status as Status,
                                                                            ),
                                                                        )}
                                                                    >
                                                                        {formatLabel(procurement.current_status)}
                                                                    </Badge>
                                                                ) : (
                                                                    flexRender(
                                                                        cell.column.columnDef.cell,
                                                                        cell.getContext(),
                                                                    )
                                                                )}
                                                            </TableCell>
                                                        );
                                                    })}
                                                </TableRow>
                                            ))}
                                        </TableBody>
                                    </Table>
                                </CardContent>
                            )}
                        </Card>
                        {rows.length > 0 && (
                            <>
                                <div className="grid min-w-0 gap-3 @2xl/list:grid-cols-2 @4xl/list:hidden">
                                    {rows.map((row) => {
                                        const procurement = row.original;
                                        const href = procurementShowUrl(userRole, procurement.id);
                                        const actionCell = row
                                            .getVisibleCells()
                                            .find((cell) => cell.column.id === 'actions');
                                        return (
                                            <Card
                                                key={row.id}
                                                className={cn(
                                                    'min-w-0',
                                                    row.getIsSelected() && 'ring-primary bg-muted/50 ring-2',
                                                )}
                                            >
                                                <CardContent className="flex min-w-0 flex-col gap-3">
                                                    <div className="flex min-w-0 items-start gap-2.5">
                                                        <Checkbox
                                                            checked={row.getIsSelected()}
                                                            onCheckedChange={(checked) => row.toggleSelected(checked)}
                                                            className="mt-0.5"
                                                            aria-label={`Select procurement ${procurement.id}`}
                                                        />
                                                        <div className="flex min-w-0 flex-1 flex-col gap-1">
                                                            <Link
                                                                href={href}
                                                                className="hover:text-primary font-semibold wrap-break-word hover:underline"
                                                            >
                                                                {procurement.title}
                                                            </Link>
                                                            <p className="text-muted-foreground font-mono text-xs wrap-break-word">
                                                                {procurement.id}
                                                            </p>
                                                        </div>
                                                        {actionCell &&
                                                            flexRender(
                                                                actionCell.column.columnDef.cell,
                                                                actionCell.getContext(),
                                                            )}
                                                    </div>
                                                    <dl className="flex min-w-0 flex-col gap-1.5 text-xs">
                                                        {[
                                                            {
                                                                label: 'Stage',
                                                                value:
                                                                    stageOptions?.[procurement.stage] ??
                                                                    formatLabel(procurement.stage),
                                                            },
                                                            {
                                                                label: 'Status',
                                                                value: formatLabel(procurement.current_status),
                                                            },
                                                            {
                                                                label: 'Mode',
                                                                value: procurement.procurement_mode_label,
                                                            },
                                                        ].map(
                                                            ({ label, value }) =>
                                                                value && (
                                                                    <div
                                                                        key={label}
                                                                        className="grid grid-cols-[3.25rem_minmax(0,1fr)] items-baseline gap-2"
                                                                    >
                                                                        <dt className="text-muted-foreground">
                                                                            {label}
                                                                        </dt>
                                                                        <dd className="wrap-break-word">
                                                                            {label === 'Status' ? (
                                                                                <Badge
                                                                                    variant="outline"
                                                                                    className={cn(
                                                                                        'h-auto max-w-full py-0.5 wrap-break-word whitespace-normal',
                                                                                        getStatusBadgeStyle(
                                                                                            procurement.current_status as Status,
                                                                                        ),
                                                                                    )}
                                                                                >
                                                                                    {value}
                                                                                </Badge>
                                                                            ) : (
                                                                                value
                                                                            )}
                                                                        </dd>
                                                                    </div>
                                                                ),
                                                        )}
                                                    </dl>
                                                    <div className="text-muted-foreground flex flex-wrap items-center gap-x-4 gap-y-1 border-t pt-2 text-xs">
                                                        <span className="flex items-center gap-1.5">
                                                            <FileIcon className="size-3.5" aria-hidden="true" />
                                                            {procurement.document_count}{' '}
                                                            {procurement.document_count === 1
                                                                ? 'document'
                                                                : 'documents'}
                                                        </span>
                                                        <time
                                                            dateTime={procurement.last_updated}
                                                            className="flex items-center gap-1.5"
                                                        >
                                                            <CalendarIcon className="size-3.5" aria-hidden="true" />
                                                            {formatDate(procurement.last_updated)}
                                                        </time>
                                                    </div>
                                                </CardContent>
                                            </Card>
                                        );
                                    })}
                                </div>
                                <div className="flex flex-wrap items-center justify-between gap-4">
                                    <Field orientation="horizontal" className="w-fit">
                                        <FieldLabel htmlFor="procurements-rows-per-page">Rows per page</FieldLabel>
                                        <Select
                                            items={PAGE_SIZE_ITEMS}
                                            value={String(pageSize)}
                                            onValueChange={(value) => {
                                                if (value !== null) handlePageSizeChange(Number(value));
                                            }}
                                        >
                                            <SelectTrigger className="w-20" id="procurements-rows-per-page">
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent>
                                                <SelectGroup>
                                                    {PAGE_SIZE_ITEMS.map(({ value, label }) => (
                                                        <SelectItem key={value} value={value}>
                                                            {label}
                                                        </SelectItem>
                                                    ))}
                                                </SelectGroup>
                                            </SelectContent>
                                        </Select>
                                    </Field>
                                    <Pagination className="mx-0 w-auto">
                                        <PaginationContent>
                                            <PaginationItem>
                                                <PaginationPrevious
                                                    href={canGoPrevious ? '#' : undefined}
                                                    aria-disabled={!canGoPrevious || undefined}
                                                    tabIndex={canGoPrevious ? undefined : -1}
                                                    className="aria-disabled:pointer-events-none aria-disabled:opacity-50"
                                                    onClick={(event) => {
                                                        event.preventDefault();
                                                        if (canGoPrevious) handlePageNavigate(pageIndex - 1);
                                                    }}
                                                />
                                            </PaginationItem>
                                            <PaginationItem>
                                                <PaginationNext
                                                    href={canGoNext ? '#' : undefined}
                                                    aria-disabled={!canGoNext || undefined}
                                                    tabIndex={canGoNext ? undefined : -1}
                                                    className="aria-disabled:pointer-events-none aria-disabled:opacity-50"
                                                    onClick={(event) => {
                                                        event.preventDefault();
                                                        if (canGoNext) handlePageNavigate(pageIndex + 1);
                                                    }}
                                                />
                                            </PaginationItem>
                                        </PaginationContent>
                                    </Pagination>
                                </div>
                            </>
                        )}
                    </>
                )}
            </div>

            <AlertDialog
                open={archiveChange !== null}
                onOpenChange={(open) => {
                    if (!open) setArchiveChange(null);
                }}
            >
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>
                            {archiveChange?.restore ? 'Restore procurement?' : 'Archive procurement?'}
                        </AlertDialogTitle>
                        <AlertDialogDescription>
                            This will move <strong>{archiveChange?.procurement.title}</strong> to the{' '}
                            {archiveChange?.restore ? 'active list.' : 'archived list. It stays on the blockchain.'}
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>Cancel</AlertDialogCancel>
                        <AlertDialogAction
                            variant={archiveChange?.restore ? 'default' : 'destructive'}
                            onClick={() => {
                                if (!archiveChange) return;
                                const url = procurementArchiveUrl(archiveChange.procurement.id);
                                if (archiveChange.restore) {
                                    router.delete(url, {
                                        preserveScroll: true,
                                        onSuccess: () => {
                                            toast.add({ type: 'success', title: 'Procurement restored' });
                                            setArchiveChange(null);
                                        },
                                        onError: () =>
                                            toast.add({ type: 'error', title: 'Failed to restore procurement' }),
                                    });
                                } else {
                                    router.post(
                                        url,
                                        { reason: 'User archived from list' },
                                        {
                                            preserveScroll: true,
                                            onSuccess: () => {
                                                toast.add({ type: 'success', title: 'Procurement archived' });
                                                setArchiveChange(null);
                                            },
                                            onError: () =>
                                                toast.add({ type: 'error', title: 'Failed to archive procurement' }),
                                        },
                                    );
                                }
                            }}
                        >
                            {archiveChange?.restore ? 'Restore' : 'Archive'}
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>

            {preProcurementDialogOpen && selectedProcurement && (
                <PreProcurementDialog
                    open={preProcurementDialogOpen}
                    onOpenChange={setPreProcurementDialogOpen}
                    pr_number={selectedProcurement.id}
                    procurementTitle={selectedProcurement.title}
                    onComplete={reloadAfterDialog}
                />
            )}
            {preBidConferenceDialogOpen && selectedProcurement && (
                <PreBidConferenceDialog
                    open={preBidConferenceDialogOpen}
                    onOpenChange={setPreBidConferenceDialogOpen}
                    pr_number={selectedProcurement.id}
                    procurementTitle={selectedProcurement.title}
                    onComplete={reloadAfterDialog}
                />
            )}
            {supplementalBidBulletinDialogOpen && selectedProcurement && (
                <SupplementalBidBulletinDialog
                    open={supplementalBidBulletinDialogOpen}
                    onOpenChange={setSupplementalBidBulletinDialogOpen}
                    pr_number={selectedProcurement.id}
                    procurementTitle={selectedProcurement.title}
                    onComplete={reloadAfterDialog}
                />
            )}
        </AppLayout>
    );
}
