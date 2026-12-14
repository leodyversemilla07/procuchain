import CorrectionDetailsSheet from '@/components/documents/correction-details-sheet';
import { ProcurementCorrectionsTab } from '@/components/procurement-corrections-tab';
import { HeroCard } from '@/components/hero-card';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Separator } from '@/components/ui/separator';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import AppLayout from '@/layouts/app-layout';
import type { Document, SharedData } from '@/types';
import { getProcurementDetailBreadcrumbs, getProcurementsListBreadcrumb } from '@/utils/breadcrumbs';
import { Head, Link, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import {
    AlertCircle,
    ArrowLeft,
    ArrowUpCircle,
    Banknote,
    Building2,
    Calendar,
    Check,
    ChevronDown,
    ClipboardList,
    Clock,
    Download,
    Edit,
    FileCheck,
    FileText,
    HardDrive,
    Hash,
    MapPin,
    MoreVertical,
    ShieldAlert,
    Eye,
    User,
    type LucideIcon,
} from 'lucide-react';
import { Fragment, useState, type ReactNode } from 'react';
import { toast } from '@/components/ui/toast';

interface DocumentRow {
    file_key: string;
    name: string;
    hash: string;
    file_size: string;
    uploaded_at: string;
    uploaded_at_label: string;
    viewer_url: string;
    download_url: string;
    txid: string | null;
    document_type: string;
    latest_correction: Document['latest_correction'] | null;
}

const TIMELINE_ICONS = {
    stage_change: ArrowUpCircle,
    document_event: FileCheck,
    correction: Edit,
    event: FileText,
};

interface TimelineDay {
    date: string;
    label: string;
    is_today: boolean;
    entries: {
        id: string;
        kind: keyof typeof TIMELINE_ICONS;
        title: string;
        description: string;
        category: string | null;
        document_count: number;
        timestamp: string;
        time: string;
    }[];
}

interface ProcurementDetails {
    pr_number: string;
    app_reference?: string;
    title: string;
    description: string;
    abc_amount: number;
    abc_amount_formatted: string;
    funding_source: string;
    category: string;
    category_label: string;
    procurement_mode: string;
    procurement_mode_label: string;
    office: string;
    end_user?: string;
    delivery_location?: string;
    delivery_date?: string;
    delivery_date_formatted?: string;
    delivery_term_days?: number;
    prepared_by?: string;
    bac_resolution_number?: string;
    bac_resolution_date?: string;
    bac_resolution_date_formatted?: string;
    philgeps_reference?: string;
    philgeps_posting_date?: string;
    philgeps_posting_date_formatted?: string;
    approved_by?: string;
    approval_date?: string;
    approval_date_formatted?: string;
    created_at: string;
    created_at_formatted: string;
}

interface ProcurementStatus {
    stage: string;
    stage_formatted: string;
    stage_description?: string;
    stage_order: number;
    current_status: string;
    status_formatted?: string;
    timestamp: string;
    formatted_date: string;
    formatted_date_only: string;
    pr_number?: string;
    procurement_title?: string;
    user_address?: string;
    progress: number;
    total_stages: number;
    phase: string;
    phase_display_name: string;
}

interface ProcurementCorrection {
    pr_number: string;
    timestamp: string;
    reason: string;
    corrected_by: string;
    correction_type: string;
    correction_type_display: string;
    changed_fields: string[];
    metadata: Record<string, unknown>;
}

interface Procurement {
    id: string;
    title: string;
    status: ProcurementStatus;
    documents: {
        count: number;
        has_current_stage_documents: boolean;
        groups: {
            stage_id: string;
            label: string;
            is_current: boolean;
            documents: DocumentRow[];
        }[];
    };
    timeline: TimelineDay[];
    details?: ProcurementDetails;
    has_corrections?: boolean;
    latest_correction?: {
        timestamp: string;
        corrected_by: string;
        reason: string;
        changed_fields: string[];
    };
    corrections?: ProcurementCorrection[];
    blockchain_write_status?: string;
    blockchain_write_error?: string | null;
}

interface WorkflowInfo {
    mode: string;
    name: string;
    stages: {
        value: string;
        display_name: string;
        url: string;
        is_completed: boolean;
        is_current: boolean;
        is_optional: boolean;
    }[];
}

interface ShowProps {
    procurement: Procurement;
    workflow?: WorkflowInfo | null;
    canCorrectProcurement: boolean;
    error?: string;
}

export default function ShowProcurement({ procurement, workflow, canCorrectProcurement, error }: ShowProps) {
    const { auth } = usePage<SharedData>().props;
    const userRole = auth?.role || auth?.user?.role || 'guest';
    const breadcrumbs = getProcurementDetailBreadcrumbs(userRole, procurement?.title);
    const details = procurement?.details;
    const [correctionDocument, setCorrectionDocument] = useState<DocumentRow>();
    const [correctionDocumentOpen, setCorrectionDocumentOpen] = useState(false);

    if (error) {
        return (
            <AppLayout breadcrumbs={breadcrumbs}>
                <Head title="Error Loading Procurement" />
                <div className="from-background to-muted/20 flex flex-1 flex-col gap-4 rounded-xl bg-linear-to-b p-4 sm:gap-6 sm:p-6">
                    <div className="flex min-h-[60vh] items-center justify-center">
                        <Card className="border-destructive/50 bg-destructive/5 w-full max-w-md shadow-md">
                            <CardHeader className="text-center">
                                <div className="bg-destructive/10 mx-auto mb-4 flex h-16 w-16 items-center justify-center rounded-full">
                                    <AlertCircle className="text-destructive h-8 w-8" aria-hidden="true" />
                                </div>
                                <CardTitle className="text-destructive text-xl">Unable to Load Procurement</CardTitle>
                                <CardDescription className="text-destructive/80 mt-2">{error}</CardDescription>
                            </CardHeader>
                            <CardContent>
                                <Button
                                    variant="outline"
                                    className="w-full"
                                    nativeButton={false}
                                    render={<Link href={getProcurementsListBreadcrumb(userRole).href} />}
                                >
                                    <ArrowLeft data-icon="inline-start" />
                                    Back to procurements
                                </Button>
                            </CardContent>
                        </Card>
                    </div>
                </div>
            </AppLayout>
        );
    }

    const { id: pr_number, title, status, timeline, documents } = procurement;
    const {
        groups: documentGroups,
        count: totalDocuments,
        has_current_stage_documents: hasCurrentStageDocuments,
    } = documents;
    const { stage_order: stageOrder, total_stages: totalStages } = status;
    const procurementModeLabel = details?.procurement_mode_label;
    const showCurrentStageEmpty = totalDocuments > 0 && stageOrder > 0 && !hasCurrentStageDocuments;

    const correctedFileKey = correctionDocument?.latest_correction?.corrected_metadata?.file_key;

    const openDocumentCorrection = (doc: DocumentRow) => {
        if (!doc.latest_correction) return;
        setCorrectionDocument(doc);
        setCorrectionDocumentOpen(true);
    };

    const handleTabChange = (value: unknown) => {
        if (value !== 'documents') {
            setCorrectionDocumentOpen(false);
            setCorrectionDocument(undefined);
        }
    };

    const detailSections: {
        title: string;
        icon: LucideIcon;
        fields: { label: string; value?: ReactNode; icon?: LucideIcon; className?: string }[];
    }[][] = details
        ? [
              [
                  {
                      title: 'Financial & Classification',
                      icon: Banknote,
                      fields: [
                          {
                              label: 'ABC Amount',
                              value: details.abc_amount_formatted,
                              className: 'text-primary text-lg font-bold',
                          },
                          { label: 'Funding Source', value: details.funding_source },
                          {
                              label: 'Category',
                              value: (
                                  <Badge variant="secondary" className="h-auto max-w-full whitespace-normal">
                                      {details.category_label}
                                  </Badge>
                              ),
                          },
                      ],
                  },
                  {
                      title: 'Office & Stakeholders',
                      icon: Building2,
                      fields: [
                          { label: 'Requesting Office', value: details.office, icon: MapPin },
                          { label: 'End User', value: details.end_user, icon: User },
                          { label: 'Prepared By', value: details.prepared_by, icon: User },
                          { label: 'Approved By', value: details.approved_by, icon: User },
                      ],
                  },
              ],
              [
                  {
                      title: 'Reference & Legal',
                      icon: ClipboardList,
                      fields: [
                          { label: 'BAC Resolution No.', value: details.bac_resolution_number },
                          { label: 'BAC Res. Date', value: details.bac_resolution_date_formatted, icon: Calendar },
                          { label: 'PhilGEPS Ref.', value: details.philgeps_reference },
                          { label: 'PhilGEPS Posting', value: details.philgeps_posting_date_formatted, icon: Calendar },
                      ],
                  },
                  {
                      title: 'Timeline & Delivery',
                      icon: Clock,
                      fields: [
                          { label: 'Created At', value: details.created_at_formatted, icon: Calendar },
                          { label: 'Approval Date', value: details.approval_date_formatted, icon: Calendar },
                          { label: 'Delivery Location', value: details.delivery_location, icon: MapPin },
                          {
                              label: 'Delivery Term',
                              value:
                                  details.delivery_date_formatted ||
                                  (details.delivery_term_days ? `${details.delivery_term_days} Days` : undefined),
                              icon: Calendar,
                          },
                      ],
                  },
              ],
          ]
        : [];

    return (
        <AppLayout breadcrumbs={breadcrumbs}>
            <Head title={`${procurement.title} | Procurement Details`} />

            <a
                href="#main-content"
                className="focus:bg-primary focus:text-primary-foreground focus:ring-ring sr-only focus:not-sr-only focus:absolute focus:z-50 focus:m-4 focus:rounded-md focus:p-3 focus:ring-2 focus:ring-offset-2 focus:outline-none"
            >
                Skip to content
            </a>

            <div
                id="main-content"
                className="from-background to-muted/20 flex min-h-0 flex-1 flex-col gap-4 rounded-xl bg-linear-to-b p-4 sm:gap-6 sm:p-6"
            >
                <Collapsible>
                    <HeroCard
                        icon={FileText}
                        title={title}
                        description={
                            <div className="mt-1 flex flex-wrap items-center gap-x-3 gap-y-1">
                                <span className="font-mono">{pr_number}</span>
                                {procurementModeLabel && <span>{procurementModeLabel}</span>}
                            </div>
                        }
                        actions={
                            workflow && workflow.stages.length > 0 ? (
                                <CollapsibleTrigger render={<Button variant="outline" size="sm" className="group" />}>
                                    <span className="group-data-panel-open:hidden">View workflow</span>
                                    <span className="hidden group-data-panel-open:inline">Hide workflow</span>
                                    <ChevronDown data-icon="inline-end" className="group-data-panel-open:rotate-180" />
                                </CollapsibleTrigger>
                            ) : null
                        }
                    >
                        <div className="mt-3 flex flex-col gap-2 border-t pt-3 lg:flex-row lg:items-center lg:justify-between">
                            <div className="min-w-0">
                                <p className="text-muted-foreground text-xs">
                                    {stageOrder > 0 && totalStages > 0
                                        ? `Stage ${stageOrder} of ${totalStages}`
                                        : 'Current stage'}
                                    {status.phase_display_name && ` · ${status.phase_display_name}`}
                                </p>
                                <p className="text-sm font-semibold wrap-break-word">
                                    {status.stage_formatted || status.stage}
                                </p>
                            </div>
                            <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
                                {status.status_formatted && (
                                    <Badge variant="secondary" className="h-auto max-w-full whitespace-normal">
                                        {status.status_formatted}
                                    </Badge>
                                )}
                                {status.timestamp && (
                                    <time dateTime={status.timestamp} className="text-muted-foreground text-xs">
                                        Updated {status.formatted_date}
                                    </time>
                                )}
                            </div>
                        </div>
                        {workflow && workflow.stages.length > 0 && (
                            <CollapsibleContent className="mt-4 flex flex-col gap-3 border-t pt-4">
                                <div>
                                    <h2 className="text-sm font-semibold">{workflow.name}</h2>
                                    {status.stage_description && (
                                        <p className="text-muted-foreground text-sm">{status.stage_description}</p>
                                    )}
                                </div>
                                <ol className="grid gap-2 sm:grid-cols-2 xl:grid-cols-3">
                                    {workflow.stages.map((stage, index) => (
                                        <li
                                            key={stage.value}
                                            aria-current={stage.is_current ? 'step' : undefined}
                                            className={cn(
                                                'flex min-w-0 flex-wrap items-start gap-2 rounded-lg border px-3 py-2 text-sm',
                                                stage.is_current && 'bg-primary/5 border-primary/30',
                                            )}
                                        >
                                            <span className="text-muted-foreground text-xs tabular-nums">
                                                {index + 1}.
                                            </span>
                                            <span className="min-w-0 flex-1 font-medium wrap-break-word">
                                                {stage.display_name}
                                            </span>
                                            {stage.is_current ? (
                                                <Badge variant="secondary">Current</Badge>
                                            ) : stage.is_completed ? (
                                                <Badge variant="outline">
                                                    <Check data-icon="inline-start" />
                                                    Done
                                                </Badge>
                                            ) : stage.is_optional ? (
                                                <Badge variant="outline">Optional</Badge>
                                            ) : null}
                                        </li>
                                    ))}
                                </ol>
                            </CollapsibleContent>
                        )}
                    </HeroCard>
                </Collapsible>

                {procurement.blockchain_write_error && (
                    <Alert variant="destructive" role="alert">
                        <AlertCircle />
                        <AlertDescription>{procurement.blockchain_write_error}</AlertDescription>
                    </Alert>
                )}

                <Tabs defaultValue="details" onValueChange={handleTabChange} className="min-w-0 gap-4 sm:gap-6">
                    <TabsList className="w-full sm:w-fit">
                        <TabsTrigger value="details" aria-label="Details tab">
                            <FileText className="hidden sm:block" aria-hidden="true" />
                            <span>Details</span>
                        </TabsTrigger>
                        <TabsTrigger value="documents" aria-label={`Documents tab, ${totalDocuments} documents`}>
                            <FileText className="hidden sm:block" aria-hidden="true" />
                            <span className="hidden sm:inline">Documents</span>
                            <span className="sm:hidden">Docs</span>
                            <Badge variant="secondary" className="ml-1 text-[10px] sm:ml-2 sm:text-xs">
                                {totalDocuments}
                            </Badge>
                        </TabsTrigger>
                        <TabsTrigger value="corrections" aria-label="Corrections tab">
                            <Edit className="hidden sm:block" aria-hidden="true" />
                            <span className="hidden sm:inline">Corrections</span>
                            <span className="sm:hidden">Fixes</span>
                            {procurement.has_corrections && (
                                <Badge variant="secondary" className="ml-1 text-[10px] sm:ml-2 sm:text-xs">
                                    ✓
                                </Badge>
                            )}
                        </TabsTrigger>
                        <TabsTrigger value="timeline" aria-label="Timeline tab">
                            <Clock className="hidden sm:block" aria-hidden="true" />
                            <span>Timeline</span>
                        </TabsTrigger>
                    </TabsList>

                    <TabsContent value="details">
                        {details ? (
                            <Card>
                                <CardHeader>
                                    <CardTitle>Procurement details</CardTitle>
                                </CardHeader>
                                <CardContent className="flex flex-col gap-5">
                                    {(details.app_reference || details.description) && (
                                        <dl className="bg-muted/30 flex flex-col gap-3 rounded-lg border p-3 sm:p-4">
                                            {details.app_reference && (
                                                <div>
                                                    <dt className="text-muted-foreground text-xs font-medium">
                                                        AIP code reference
                                                    </dt>
                                                    <dd className="font-medium wrap-break-word">
                                                        {details.app_reference}
                                                    </dd>
                                                </div>
                                            )}
                                            {details.description && (
                                                <div>
                                                    <dt className="text-muted-foreground text-xs font-medium">
                                                        Description
                                                    </dt>
                                                    <dd className="text-sm wrap-break-word whitespace-pre-wrap">
                                                        {details.description}
                                                    </dd>
                                                </div>
                                            )}
                                        </dl>
                                    )}

                                    {detailSections.map((section, index) => {
                                        const visibleSections = section.filter(({ fields }) =>
                                            fields.some(({ value }) => Boolean(value)),
                                        );
                                        return (
                                            visibleSections.length > 0 && (
                                                <Fragment key={section[0].title}>
                                                    {index > 0 && <Separator />}
                                                    <div className="grid gap-5 lg:grid-cols-2">
                                                        {visibleSections.map(({ title, icon: Icon, fields }) => (
                                                            <section
                                                                key={title}
                                                                className="flex min-w-0 flex-col gap-3"
                                                            >
                                                                <h3 className="flex items-center gap-2 text-sm font-semibold">
                                                                    <Icon
                                                                        className="text-muted-foreground shrink-0"
                                                                        aria-hidden="true"
                                                                    />
                                                                    {title}
                                                                </h3>
                                                                <dl className="grid gap-3 sm:grid-cols-2">
                                                                    {fields.map(
                                                                        ({
                                                                            label,
                                                                            value,
                                                                            icon: FieldIcon,
                                                                            className,
                                                                        }) =>
                                                                            value ? (
                                                                                <div
                                                                                    key={label}
                                                                                    className="flex min-w-0 flex-col gap-0.5"
                                                                                >
                                                                                    <dt className="text-muted-foreground flex items-center gap-1.5 text-xs font-medium">
                                                                                        {FieldIcon && (
                                                                                            <FieldIcon aria-hidden="true" />
                                                                                        )}
                                                                                        {label}
                                                                                    </dt>
                                                                                    <dd
                                                                                        className={cn(
                                                                                            'text-sm font-medium wrap-break-word',
                                                                                            className,
                                                                                        )}
                                                                                    >
                                                                                        {value}
                                                                                    </dd>
                                                                                </div>
                                                                            ) : null,
                                                                    )}
                                                                </dl>
                                                            </section>
                                                        ))}
                                                    </div>
                                                </Fragment>
                                            )
                                        );
                                    })}
                                </CardContent>
                            </Card>
                        ) : (
                            <Card className="border-sidebar-border/70 dark:border-sidebar-border shadow-md">
                                <CardContent className="p-6">
                                    <Empty>
                                        <EmptyHeader>
                                            <EmptyMedia variant="icon">
                                                <AlertCircle className="text-muted-foreground" />
                                            </EmptyMedia>
                                            <EmptyTitle>No Details Available</EmptyTitle>
                                            <EmptyDescription>
                                                Procurement details are not available at this time.
                                            </EmptyDescription>
                                        </EmptyHeader>
                                    </Empty>
                                </CardContent>
                            </Card>
                        )}
                    </TabsContent>

                    <TabsContent value="documents" className="flex flex-col gap-4">
                        <div className="flex items-start justify-between gap-3">
                            <div>
                                <h2 className="text-base font-semibold">Procurement documents</h2>
                                <p className="text-muted-foreground text-sm">
                                    Browse uploaded files by workflow stage.
                                </p>
                            </div>
                            <Badge variant="secondary">
                                {totalDocuments} {totalDocuments === 1 ? 'file' : 'files'}
                            </Badge>
                        </div>

                        {showCurrentStageEmpty && (
                            <Alert>
                                <FileText />
                                <AlertDescription>
                                    No documents have been uploaded for {status.stage_formatted || status.stage} yet.
                                </AlertDescription>
                            </Alert>
                        )}

                        {documentGroups.length > 0 ? (
                            documentGroups.map(({ stage_id, label, is_current, documents }) => (
                                <section key={stage_id} className="flex min-w-0 flex-col gap-2">
                                    <div className="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
                                        <h3 className="min-w-0 font-medium wrap-break-word">{label}</h3>
                                        <Badge variant="outline">{documents.length}</Badge>
                                        {is_current && <Badge variant="secondary">Current stage</Badge>}
                                    </div>
                                    <ul className="flex min-w-0 flex-col gap-2">
                                        {documents.map((doc) => {
                                            const copyHash = async () => {
                                                if (!doc.hash) return;
                                                try {
                                                    await navigator.clipboard.writeText(doc.hash);
                                                    toast.add({ type: 'success', title: 'Hash copied to clipboard' });
                                                } catch (error) {
                                                    toast.add({
                                                        type: 'error',
                                                        title: 'Failed to copy hash: ' + String(error),
                                                    });
                                                }
                                            };

                                            return (
                                                <li
                                                    key={doc.file_key}
                                                    className="bg-card min-w-0 rounded-xl border p-3 sm:p-4"
                                                >
                                                    <Collapsible className="min-w-0">
                                                        <div className="grid min-w-0 gap-3 sm:grid-cols-[minmax(0,1fr)_auto] sm:items-center">
                                                            <div className="flex min-w-0 items-start gap-3">
                                                                <div className="bg-primary/10 text-primary flex size-8 shrink-0 items-center justify-center rounded-lg">
                                                                    <FileText aria-hidden="true" />
                                                                </div>
                                                                <div className="flex min-w-0 flex-col gap-1">
                                                                    <h4 className="text-sm font-semibold wrap-break-word">
                                                                        {doc.name}
                                                                    </h4>
                                                                    <div className="text-muted-foreground flex flex-wrap items-center gap-x-3 gap-y-1 text-xs">
                                                                        <span className="flex items-center gap-1">
                                                                            <HardDrive aria-hidden="true" />
                                                                            {doc.file_size}
                                                                        </span>
                                                                        <time
                                                                            dateTime={doc.uploaded_at}
                                                                            className="flex items-center gap-1"
                                                                        >
                                                                            <Calendar aria-hidden="true" />
                                                                            {doc.uploaded_at_label}
                                                                        </time>
                                                                        {doc.latest_correction && (
                                                                            <Badge variant="outline">Corrected</Badge>
                                                                        )}
                                                                    </div>
                                                                </div>
                                                            </div>
                                                            <div className="flex flex-wrap items-center gap-1.5">
                                                                <Button
                                                                    variant="outline"
                                                                    size="sm"
                                                                    nativeButton={false}
                                                                    render={
                                                                        <Link
                                                                            href={doc.viewer_url}
                                                                            aria-label={`View PDF: ${doc.name}`}
                                                                        />
                                                                    }
                                                                >
                                                                    <Eye data-icon="inline-start" />
                                                                    View PDF
                                                                </Button>
                                                                <DropdownMenu>
                                                                    <DropdownMenuTrigger
                                                                        render={
                                                                            <Button
                                                                                variant="ghost"
                                                                                size="icon-sm"
                                                                                aria-label={`More actions for ${doc.name}`}
                                                                            />
                                                                        }
                                                                    >
                                                                        <MoreVertical />
                                                                    </DropdownMenuTrigger>
                                                                    <DropdownMenuContent align="end">
                                                                        <DropdownMenuGroup>
                                                                            <DropdownMenuItem
                                                                                render={
                                                                                    <a
                                                                                        href={doc.download_url}
                                                                                        download
                                                                                    />
                                                                                }
                                                                            >
                                                                                <Download />
                                                                                Download file
                                                                            </DropdownMenuItem>
                                                                            <DropdownMenuItem
                                                                                disabled={!doc.hash}
                                                                                onClick={() => void copyHash()}
                                                                            >
                                                                                <Hash />
                                                                                Copy hash
                                                                            </DropdownMenuItem>
                                                                            {doc.latest_correction && (
                                                                                <DropdownMenuItem
                                                                                    onClick={() =>
                                                                                        openDocumentCorrection(doc)
                                                                                    }
                                                                                >
                                                                                    <ShieldAlert />
                                                                                    View correction
                                                                                </DropdownMenuItem>
                                                                            )}
                                                                        </DropdownMenuGroup>
                                                                    </DropdownMenuContent>
                                                                </DropdownMenu>
                                                            </div>
                                                        </div>

                                                        {doc.hash && (
                                                            <div className="mt-2">
                                                                <CollapsibleTrigger
                                                                    render={
                                                                        <Button
                                                                            variant="ghost"
                                                                            size="sm"
                                                                            className="group text-muted-foreground"
                                                                        />
                                                                    }
                                                                >
                                                                    <ChevronDown
                                                                        data-icon="inline-start"
                                                                        className="group-data-panel-open:rotate-180"
                                                                    />
                                                                    Technical details
                                                                </CollapsibleTrigger>
                                                                <CollapsibleContent className="mt-2 rounded-lg border p-3">
                                                                    <dl className="min-w-0">
                                                                        <dt className="text-muted-foreground text-xs font-medium">
                                                                            Document hash
                                                                        </dt>
                                                                        <dd className="font-mono text-xs break-all">
                                                                            {doc.hash}
                                                                        </dd>
                                                                    </dl>
                                                                </CollapsibleContent>
                                                            </div>
                                                        )}
                                                    </Collapsible>
                                                </li>
                                            );
                                        })}
                                    </ul>
                                </section>
                            ))
                        ) : (
                            <Card className="border-dashed">
                                <CardContent>
                                    <Empty>
                                        <EmptyHeader>
                                            <EmptyMedia variant="icon">
                                                <FileText />
                                            </EmptyMedia>
                                            <EmptyTitle>No documents yet</EmptyTitle>
                                            <EmptyDescription>
                                                Uploaded files will appear here as the procurement progresses.
                                            </EmptyDescription>
                                        </EmptyHeader>
                                    </Empty>
                                </CardContent>
                            </Card>
                        )}

                        {correctionDocument?.latest_correction && (
                            <CorrectionDetailsSheet
                                open={correctionDocumentOpen}
                                onOpenChange={setCorrectionDocumentOpen}
                                correction={{
                                    txid: correctionDocument.latest_correction.txid,
                                    timestamp: correctionDocument.latest_correction.timestamp,
                                    correction_type: correctionDocument.latest_correction.correction_type,
                                    action: correctionDocument.latest_correction.action as 'replace' | 'invalidate',
                                    reason: correctionDocument.latest_correction.reason,
                                    corrected_by: correctionDocument.latest_correction.corrected_by,
                                    original_txid: correctionDocument.txid || '',
                                    original_document_hash: correctionDocument.hash || '',
                                    document_hash: correctionDocument.latest_correction.corrected_metadata?.hash || '',
                                    file_name: correctionDocument.latest_correction.corrected_metadata?.file_name || '',
                                    file_key: typeof correctedFileKey === 'string' ? correctedFileKey : '',
                                    document_type: correctionDocument.document_type || '',
                                    document_type_display: correctionDocument.name,
                                    corrected_metadata: correctionDocument.latest_correction.corrected_metadata,
                                }}
                                pr_number={pr_number}
                                documentHash={correctionDocument.hash}
                            />
                        )}
                    </TabsContent>

                    <TabsContent value="corrections">
                        <ProcurementCorrectionsTab
                            prNumber={procurement.id}
                            canSubmit={canCorrectProcurement}
                            latestCorrection={procurement.latest_correction}
                            corrections={procurement.corrections}
                            procurement={
                                details
                                    ? {
                                          title: details.title,
                                          description: details.description,
                                          abc_amount: details.abc_amount,
                                          formatted_abc_amount: details.abc_amount_formatted,
                                          funding_source: details.funding_source,
                                          category: details.category,
                                          procurement_mode: details.procurement_mode,
                                          office: details.office,
                                          end_user: details.end_user || '',
                                          bac_resolution_number: details.bac_resolution_number || '',
                                          bac_resolution_date: details.bac_resolution_date || '',
                                          philgeps_reference: details.philgeps_reference || '',
                                          philgeps_posting_date: details.philgeps_posting_date || '',
                                          approved_by: details.approved_by || '',
                                          approval_date: details.approval_date || '',
                                      }
                                    : undefined
                            }
                        />
                    </TabsContent>

                    <TabsContent value="timeline">
                        {timeline.length > 0 ? (
                            <Card>
                                <CardHeader>
                                    <CardTitle>Activity timeline</CardTitle>
                                    <CardDescription>Stage changes and other events, newest first.</CardDescription>
                                </CardHeader>
                                <CardContent className="flex flex-col gap-5">
                                    {timeline.map(({ date, label, is_today, entries }) => (
                                        <section key={date} className="flex flex-col gap-2">
                                            <h3 className="flex items-center gap-2 text-sm font-semibold">
                                                <Calendar className="text-muted-foreground" aria-hidden="true" />
                                                <time dateTime={date}>{label}</time>
                                                {is_today && <Badge variant="secondary">Today</Badge>}
                                            </h3>
                                            <ol className="ml-2 flex flex-col gap-2 border-l pl-3 sm:ml-3 sm:pl-4">
                                                {entries.map(
                                                    ({
                                                        id,
                                                        kind,
                                                        title,
                                                        description,
                                                        category,
                                                        document_count,
                                                        timestamp,
                                                        time,
                                                    }) => {
                                                        const Icon = TIMELINE_ICONS[kind];

                                                        return (
                                                            <li
                                                                key={id}
                                                                className="bg-muted/30 flex min-w-0 items-start gap-3 rounded-lg p-3"
                                                            >
                                                                <Icon
                                                                    className="text-muted-foreground mt-0.5 shrink-0"
                                                                    aria-hidden="true"
                                                                />
                                                                <div className="min-w-0 flex-1">
                                                                    <div className="flex flex-wrap items-baseline justify-between gap-x-2 gap-y-1">
                                                                        <p className="min-w-0 font-medium wrap-break-word">
                                                                            {title}
                                                                        </p>
                                                                        <time
                                                                            dateTime={timestamp}
                                                                            className="text-muted-foreground text-xs tabular-nums"
                                                                        >
                                                                            {time}
                                                                        </time>
                                                                    </div>
                                                                    {description && (
                                                                        <p className="text-muted-foreground text-sm wrap-break-word">
                                                                            {description}
                                                                        </p>
                                                                    )}
                                                                    {category && (
                                                                        <Badge
                                                                            variant="outline"
                                                                            className="mt-1 h-auto max-w-full whitespace-normal"
                                                                        >
                                                                            {category}
                                                                        </Badge>
                                                                    )}
                                                                    {document_count > 0 && (
                                                                        <p className="text-muted-foreground mt-1 text-xs">
                                                                            {document_count}{' '}
                                                                            {document_count === 1
                                                                                ? 'document'
                                                                                : 'documents'}{' '}
                                                                            processed
                                                                        </p>
                                                                    )}
                                                                </div>
                                                            </li>
                                                        );
                                                    },
                                                )}
                                            </ol>
                                        </section>
                                    ))}
                                </CardContent>
                            </Card>
                        ) : (
                            <Card className="border-dashed">
                                <CardContent>
                                    <Empty>
                                        <EmptyHeader>
                                            <EmptyMedia variant="icon">
                                                <Clock />
                                            </EmptyMedia>
                                            <EmptyTitle>No timeline events yet</EmptyTitle>
                                            <EmptyDescription>
                                                Stage changes and other activity will appear here as the procurement
                                                progresses.
                                            </EmptyDescription>
                                        </EmptyHeader>
                                    </Empty>
                                </CardContent>
                            </Card>
                        )}
                    </TabsContent>
                </Tabs>
            </div>
        </AppLayout>
    );
}
