import DocumentInfoCard from '@/components/pdf-viewer/document-info-card';
import PdfViewerHeader from '@/components/pdf-viewer/pdf-viewer-header';
import PdfViewerPane from '@/components/pdf-viewer/pdf-viewer-pane';
import RecentViewersCard from '@/components/pdf-viewer/recent-viewers-card';
import StatisticsCards from '@/components/pdf-viewer/statistics-cards';
import ViewsByRoleCard from '@/components/pdf-viewer/views-by-role-card';
import AppLayout from '@/layouts/app-layout';
import { DocumentView, PdfDocument, SharedData, ViewStats } from '@/types';
import {
    getDashboardBreadcrumb,
    getProcurementDetailBreadcrumb,
    getProcurementsListBreadcrumb,
} from '@/utils/breadcrumbs';
import { Head, usePage } from '@inertiajs/react';
import { useRef, useState } from 'react';

interface Props {
    document: PdfDocument;
    fileKey: string;
    pdfUrl: string;
    viewStats: ViewStats;
    recentViews: DocumentView[];
}

export default function PdfViewer({ document, fileKey, pdfUrl, viewStats, recentViews }: Props) {
    const { auth } = usePage<SharedData>().props;
    const role = auth.role ?? auth.user?.role ?? undefined;
    const breadcrumbs = [
        getDashboardBreadcrumb(role),
        getProcurementsListBreadcrumb(role),
        { ...getProcurementDetailBreadcrumb(role, document.pr_number), title: document.procurement_title },
        { title: document.document_type_display, href: '#' },
    ];
    const [pdfLoading, setPdfLoading] = useState(true);
    const [pdfError, setPdfError] = useState(false);
    const statisticsPanelRef = useRef<HTMLDivElement>(null);

    return (
        <AppLayout breadcrumbs={breadcrumbs}>
            <Head title={`PDF Viewer - ${document.document_type_display}`} />
            <div className="from-background to-muted/20 flex flex-1 flex-col gap-4 rounded-xl bg-linear-to-b p-4 sm:gap-6 sm:p-6">
                <PdfViewerHeader document={document} pdfUrl={pdfUrl} viewStats={viewStats} pdfError={pdfError} />
                <div className="grid grid-cols-1 gap-4 sm:gap-6 lg:grid-cols-3">
                    <div className="order-2 lg:order-1 lg:col-span-2">
                        <PdfViewerPane
                            pdfUrl={pdfUrl}
                            pdfHeight={800}
                            pdfLoading={pdfLoading}
                            pdfError={pdfError}
                            onLoadingChange={setPdfLoading}
                            onErrorChange={setPdfError}
                        />
                    </div>
                    <div ref={statisticsPanelRef} className="order-1 flex flex-col gap-4 sm:gap-6 lg:order-2">
                        <StatisticsCards viewStats={viewStats} />
                        <DocumentInfoCard document={document} fileKey={fileKey} viewStats={viewStats} />
                        <ViewsByRoleCard viewStats={viewStats} />
                        <RecentViewersCard recentViews={recentViews} />
                    </div>
                </div>
            </div>
        </AppLayout>
    );
}
