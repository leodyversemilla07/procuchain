import DocumentInfoCard from '@/components/pdf-viewer/document-info-card';
import PdfViewerHeader from '@/components/pdf-viewer/pdf-viewer-header';
import PdfViewerPane from '@/components/pdf-viewer/pdf-viewer-pane';
import RecentViewersCard from '@/components/pdf-viewer/recent-viewers-card';
import { Badge } from '@/components/ui/badge';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import AppLayout from '@/layouts/app-layout';
import { DocumentView, PdfDocument, SharedData, ViewStats } from '@/types';
import {
    getDashboardBreadcrumb,
    getProcurementDetailBreadcrumb,
    getProcurementsListBreadcrumb,
} from '@/utils/breadcrumbs';
import { formatRole, getRoleBadgeColor } from '@/utils/pdf-viewer/helpers';
import { Head, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import { Activity, BarChart3, Calendar, Eye, Users } from 'lucide-react';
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
                        <div className="grid grid-cols-2 gap-3 sm:gap-4">
                            <Card className="border-sidebar-border/70 dark:border-sidebar-border shadow-md">
                                <CardContent className="p-3 sm:p-4">
                                    <div className="flex items-center justify-between">
                                        <div>
                                            <p className="text-muted-foreground text-xs sm:text-sm">Total Views</p>
                                            <p className="text-xl font-bold sm:text-2xl">{viewStats.total_views}</p>
                                        </div>
                                        <Eye className="text-muted-foreground h-6 w-6 sm:h-8 sm:w-8" />
                                    </div>
                                </CardContent>
                            </Card>
                            <Card className="border-sidebar-border/70 dark:border-sidebar-border shadow-md">
                                <CardContent className="p-3 sm:p-4">
                                    <div className="flex items-center justify-between">
                                        <div>
                                            <p className="text-muted-foreground text-xs sm:text-sm">Unique Viewers</p>
                                            <p className="text-xl font-bold sm:text-2xl">{viewStats.unique_viewers}</p>
                                        </div>
                                        <Users className="text-muted-foreground h-6 w-6 sm:h-8 sm:w-8" />
                                    </div>
                                </CardContent>
                            </Card>
                            <Card className="border-sidebar-border/70 dark:border-sidebar-border shadow-md">
                                <CardContent className="p-3 sm:p-4">
                                    <div className="flex items-center justify-between">
                                        <div>
                                            <p className="text-muted-foreground text-xs sm:text-sm">Today</p>
                                            <p className="text-xl font-bold sm:text-2xl">{viewStats.today_views}</p>
                                        </div>
                                        <Calendar className="text-muted-foreground h-6 w-6 sm:h-8 sm:w-8" />
                                    </div>
                                </CardContent>
                            </Card>
                            <Card className="border-sidebar-border/70 dark:border-sidebar-border shadow-md">
                                <CardContent className="p-3 sm:p-4">
                                    <div className="flex items-center justify-between">
                                        <div>
                                            <p className="text-muted-foreground text-xs sm:text-sm">This Week</p>
                                            <p className="text-xl font-bold sm:text-2xl">{viewStats.week_views}</p>
                                        </div>
                                        <Activity className="text-muted-foreground h-6 w-6 sm:h-8 sm:w-8" />
                                    </div>
                                </CardContent>
                            </Card>
                        </div>
                        <DocumentInfoCard document={document} fileKey={fileKey} viewStats={viewStats} />
                        <Card className="border-sidebar-border/70 dark:border-sidebar-border shadow-md">
                            <CardHeader>
                                <CardTitle className="flex items-center gap-2 text-base sm:text-lg">
                                    <BarChart3 />
                                    Views by Role
                                </CardTitle>
                            </CardHeader>
                            <CardContent>
                                <div className="flex flex-col gap-2">
                                    {Object.entries(viewStats.views_by_role).map(([role, count]) => (
                                        <div key={role} className="flex items-center justify-between">
                                            <Badge
                                                variant="secondary"
                                                className={cn('text-xs', getRoleBadgeColor(role))}
                                            >
                                                {formatRole(role)}
                                            </Badge>
                                            <span className="text-xs font-medium sm:text-sm">{count}</span>
                                        </div>
                                    ))}
                                </div>
                            </CardContent>
                        </Card>
                        <RecentViewersCard recentViews={recentViews} />
                    </div>
                </div>
            </div>
        </AppLayout>
    );
}
