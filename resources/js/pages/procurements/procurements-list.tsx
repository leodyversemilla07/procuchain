import { HeroCard } from '@/components/hero-card';
import { PreBidConferenceDialog } from '@/components/pre-bid-conference-dialog';
import { PreProcurementDialog } from '@/components/pre-procurement-conference-dialog';
import { createColumns } from '@/components/procurements-list/columns';
import { ProcurementsDataTable } from '@/components/procurements-list/data-table';
import type { ProcurementFilterOption } from '@/components/procurements-list/procurement-filters-toolbar';
import { StatsGrid, type StatsGridItem } from '@/components/stats-grid';
import { SupplementalBidBulletinDialog } from '@/components/supplemental-bid-bulletin-dialog';
import { Button } from '@/components/ui/button';
import { useProcurementList } from '@/hooks/use-procurement-list';
import AppLayout from '@/layouts/app-layout';
import type { ProcurementListItem, SharedData } from '@/types';
import { getProcurementListBreadcrumbs } from '@/utils/breadcrumbs';
import { procurementInitiationUrl, procurementListUrl } from '@/utils/procurement-urls';
import { Head, Link, router, usePage } from '@inertiajs/react';
import { Activity, Archive, Clock, FileText, Plus } from 'lucide-react';
import { useCallback, useEffect, useRef, useState } from 'react';
import { toast } from 'sonner';

interface PaginationMeta {
    total: number;
    page: number;
    per_page: number;
}

interface ProcurementFilters {
    search?: string | null;
    status?: string | null;
    stage?: string | null;
}

interface ShowProps {
    procurements: ProcurementListItem[];
    pagination?: PaginationMeta;
    stageOptions?: Record<string, string>;
    filters?: ProcurementFilters;
    isArchived?: boolean;
    total?: number;
    error?: string;
}

interface FilterOverrides {
    search?: string;
    stage?: string;
    page?: number;
    per_page?: number;
    archived?: boolean;
}

const FALLBACK_STAGE_OPTIONS: ProcurementFilterOption[] = [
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

export default function ProcurementsList({
    procurements: initialProcurements,
    pagination,
    stageOptions,
    filters,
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
    const [lastRefreshed, setLastRefreshed] = useState(new Date());
    const [isRefreshing, setIsRefreshing] = useState(false);
    const firstSearchRun = useRef(true);
    const currentFilters = useRef({ searchValue, stageFilter, pageSize, isArchived });
    currentFilters.current = { searchValue, stageFilter, pageSize, isArchived };

    const {
        procurements,
        error,
        preProcurementDialogOpen,
        preBidConferenceDialogOpen,
        supplementalBidBulletinDialogOpen,
        selectedProcurement,
        setSelectedRows,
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
            const archived = overrides.archived ?? current.isArchived;

            if (search) query.search = search;
            if (stage && stage !== 'all') query.stage = stage;
            if (archived) query.archived = '1';

            router.get(listUrl, query, {
                replace: true,
                preserveScroll: true,
                preserveState: true,
                only: ['procurements', 'pagination', 'filters', 'isArchived'],
            });
        },
        [listUrl],
    );

    useEffect(() => {
        if (firstSearchRun.current) {
            firstSearchRun.current = false;
            return;
        }

        const timeout = setTimeout(() => navigate({ search: searchValue, page: 1 }), 500);
        return () => clearTimeout(timeout);
    }, [searchValue, navigate]);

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
            only: ['procurements', 'pagination', 'filters', 'isArchived'],
            onSuccess: () => {
                setLastRefreshed(new Date());
                toast.success('Procurement data refreshed');
            },
            onError: () => toast.error('Failed to refresh procurement data'),
            onFinish: () => setIsRefreshing(false),
        });
    }, []);

    const reloadAfterDialog = useCallback(() => {
        router.reload({ only: ['procurements', 'pagination'] });
    }, []);

    const completedCount = procurements.filter(
        (procurement) =>
            procurement.current_status === 'completed' ||
            procurement.current_status === 'completion_documents_uploaded',
    ).length;
    const inProgressCount = procurements.filter((procurement) => {
        const status = procurement.current_status;
        return (
            status !== 'completed' && status !== 'completion_documents_uploaded' && status !== 'procurement_submitted'
        );
    }).length;
    const documentTotal = procurements.reduce((sum, procurement) => sum + (Number(procurement.document_count) || 0), 0);

    const statsItems: StatsGridItem[] = [
        {
            id: 'total-procurements',
            label: 'Total',
            value: pagination?.total ?? total,
            icon: Archive,
            iconClassName: 'bg-muted text-muted-foreground',
        },
        {
            id: 'in-progress-procurements',
            label: 'In Progress',
            value: inProgressCount,
            icon: Activity,
            iconClassName: 'bg-muted text-muted-foreground',
        },
        {
            id: 'completed-procurements',
            label: 'Completed',
            value: completedCount,
            icon: Clock,
            iconClassName: 'bg-muted text-muted-foreground',
        },
        {
            id: 'documents-count',
            label: 'Documents',
            value: documentTotal,
            icon: FileText,
            iconClassName: 'bg-muted text-muted-foreground',
        },
    ];

    const stageFilterOptions = stageOptions
        ? [
              { label: 'All Stages', value: 'all' },
              ...Object.entries(stageOptions).map(([value, label]) => ({ label, value })),
          ]
        : FALLBACK_STAGE_OPTIONS;

    const columns = createColumns({
        userRole,
        isArchived,
        onOpenPreProcurementDialog: handleOpenPreProcurementDialog,
        onOpenPreBidDialog: handleOpenPreBidDialog,
        onOpenSupplementalBidBulletinDialog: handleOpenSupplementalBidBulletinDialog,
    });

    return (
        <AppLayout breadcrumbs={breadcrumbs}>
            <Head title="Procurement List" />
            <div className="from-background to-muted/20 flex h-full flex-1 flex-col gap-4 rounded-xl bg-linear-to-b p-4 sm:gap-6 sm:p-6">
                <HeroCard
                    icon={FileText}
                    title="Procurement List"
                    description={
                        isArchived
                            ? 'View archived procurement items.'
                            : 'View and manage procurement items across all stages.'
                    }
                    actions={
                        !isArchived &&
                        auth?.can?.manageProcurement && (
                            <Button
                                nativeButton={false}
                                className="shrink-0"
                                render={
                                    <Link
                                        href={procurementInitiationUrl()}
                                        className="flex items-center justify-center gap-2"
                                    />
                                }
                            >
                                <Plus />
                                <span>New Procurement</span>
                            </Button>
                        )
                    }
                />

                <StatsGrid items={statsItems} userRole={userRole} />

                <ProcurementsDataTable
                    columns={columns}
                    data={procurements}
                    loading={false}
                    error={error || null}
                    userRole={userRole}
                    onRowSelectionChange={setSelectedRows}
                    onOpenPreProcurementDialog={handleOpenPreProcurementDialog}
                    onOpenPreBidDialog={handleOpenPreBidDialog}
                    onOpenSupplementalBidBulletinDialog={handleOpenSupplementalBidBulletinDialog}
                    serverTotal={pagination?.total ?? total}
                    pageIndex={pageIndex}
                    pageSize={pageSize}
                    onNavigatePage={handlePageNavigate}
                    onChangePageSize={handlePageSizeChange}
                    searchValue={searchValue}
                    onSearchChange={setSearchValue}
                    stageValue={stageFilter}
                    onStageChange={handleStageChange}
                    stageOptions={stageFilterOptions}
                    onRefresh={handleRefresh}
                    refreshDisabled={isRefreshing}
                    isRefreshing={isRefreshing}
                    lastRefreshed={lastRefreshed}
                    isArchived={isArchived}
                    onArchivedChange={handleArchivedChange}
                />
            </div>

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
