import { AlertCircle, ArrowLeft, Clock, Edit, FileText } from 'lucide-react';

import { ProcurementCorrectionsTab } from '@/components/show-procurement/corrections-tab';
import { DetailsTab } from '@/components/show-procurement/details-tab';
import { DocumentsTab } from '@/components/show-procurement/documents-tab';
import { ProcurementHeader } from '@/components/show-procurement/procurement-header';
import { TimelineTab } from '@/components/show-procurement/timeline-tab';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import AppLayout from '@/layouts/app-layout';
import type { Document, Event, SharedData, TimelineItem } from '@/types';
import { getProcurementDetailBreadcrumbs } from '@/utils/breadcrumbs';
import { Head, usePage } from '@inertiajs/react';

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
    documents: Document[];
    events: Event[];
    timeline?: TimelineItem[];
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
    error?: string;
}

export default function ShowProcurement({ procurement, workflow, error }: ShowProps) {
    const { auth } = usePage<SharedData>().props;
    const userRole = auth?.role || auth?.user?.role || 'guest';
    const breadcrumbs = getProcurementDetailBreadcrumbs(userRole, procurement?.title);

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
                                <Button variant="outline" className="w-full" onClick={() => window.history.back()}>
                                    <ArrowLeft aria-hidden="true" />
                                    Go Back
                                </Button>
                            </CardContent>
                        </Card>
                    </div>
                </div>
            </AppLayout>
        );
    }

    const totalDocuments = procurement.documents?.length ?? 0;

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
                <ProcurementHeader
                    title={procurement.title}
                    pr_number={procurement.id}
                    status={procurement.status}
                    procurementMode={procurement.details?.procurement_mode}
                    procurementModeLabel={procurement.details?.procurement_mode_label}
                    workflow={workflow ?? undefined}
                />

                {procurement.blockchain_write_error && (
                    <p role="alert" className="text-destructive text-sm">
                        {procurement.blockchain_write_error}
                    </p>
                )}

                <Tabs defaultValue="details" className="w-full">
                    <TabsList className="w-full sm:w-auto">
                        <TabsTrigger value="details" aria-label="Details tab">
                            <FileText aria-hidden="true" />
                            <span>Details</span>
                        </TabsTrigger>
                        <TabsTrigger value="documents" aria-label={`Documents tab, ${totalDocuments} documents`}>
                            <FileText aria-hidden="true" />
                            <span className="hidden sm:inline">Documents</span>
                            <span className="sm:hidden">Docs</span>
                            <Badge variant="secondary" className="ml-1 text-[10px] sm:ml-2 sm:text-xs">
                                {totalDocuments}
                            </Badge>
                        </TabsTrigger>
                        <TabsTrigger value="corrections" aria-label="Corrections tab">
                            <Edit aria-hidden="true" />
                            <span className="hidden sm:inline">Corrections</span>
                            <span className="sm:hidden">Fixes</span>
                            {procurement.has_corrections && (
                                <Badge variant="secondary" className="ml-1 text-[10px] sm:ml-2 sm:text-xs">
                                    ✓
                                </Badge>
                            )}
                        </TabsTrigger>
                        <TabsTrigger value="timeline" aria-label="Timeline tab">
                            <Clock aria-hidden="true" />
                            <span>Timeline</span>
                        </TabsTrigger>
                    </TabsList>

                    <TabsContent value="details" className="mt-4 sm:mt-6">
                        {procurement.details ? (
                            <DetailsTab details={procurement.details} />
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

                    <TabsContent value="documents" className="mt-4 sm:mt-6">
                        <DocumentsTab documents={procurement.documents} />
                    </TabsContent>

                    <TabsContent value="corrections" className="mt-4 sm:mt-6">
                        <ProcurementCorrectionsTab
                            prNumber={procurement.id}
                            hasCorrections={procurement.has_corrections || false}
                            latestCorrection={procurement.latest_correction}
                            corrections={procurement.corrections}
                            procurement={
                                procurement.details
                                    ? {
                                          title: procurement.details.title,
                                          description: procurement.details.description,
                                          abc_amount: procurement.details.abc_amount,
                                          formatted_abc_amount: procurement.details.abc_amount_formatted,
                                          funding_source: procurement.details.funding_source,
                                          category: procurement.details.category,
                                          procurement_mode: procurement.details.procurement_mode,
                                          office: procurement.details.office,
                                          end_user: procurement.details.end_user || '',
                                          bac_resolution_number: procurement.details.bac_resolution_number || '',
                                          bac_resolution_date: procurement.details.bac_resolution_date || '',
                                          philgeps_reference: procurement.details.philgeps_reference || '',
                                          philgeps_posting_date: procurement.details.philgeps_posting_date || '',
                                          approved_by: procurement.details.approved_by || '',
                                          approval_date: procurement.details.approval_date || '',
                                      }
                                    : undefined
                            }
                        />
                    </TabsContent>

                    <TabsContent value="timeline" className="mt-4 sm:mt-6">
                        <TimelineTab timeline={procurement.timeline} events={procurement.events} />
                    </TabsContent>
                </Tabs>
            </div>
        </AppLayout>
    );
}
