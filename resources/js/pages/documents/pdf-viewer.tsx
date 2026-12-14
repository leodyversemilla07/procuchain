import { DocumentCorrectionSheet } from '@/components/documents/document-correction-sheet';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle, SheetTrigger } from '@/components/ui/sheet';
import { Spinner } from '@/components/ui/spinner';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import AppLayout from '@/layouts/app-layout';
import { truncateAtWord } from '@/lib/utils';
import { DocumentView, PdfDocument, SharedData, UserRole, ViewStats } from '@/types';
import {
    getDashboardBreadcrumb,
    getProcurementDetailBreadcrumb,
    getProcurementsListBreadcrumb,
} from '@/utils/breadcrumbs';
import {
    formatFileSize,
    formatRole,
    formatStatus,
    formatTimestamp,
    formatUserAddress,
    getRoleBadgeColor,
    getStageIcon,
    getStatusBadgeColor,
    getStatusIcon,
} from '@/utils/pdf-viewer/helpers';
import { Head, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import {
    Activity,
    AlertTriangle,
    BarChart3,
    Building2,
    Calendar,
    CalendarDays,
    ChevronLeft,
    ChevronRight,
    Clock,
    Download,
    Eye,
    FileText,
    Globe,
    HardDrive,
    Hash,
    Shield,
    Target,
    Users,
    ZoomIn,
    ZoomOut,
} from 'lucide-react';
import pdfWorkerUrl from 'pdfjs-dist/build/pdf.worker.min.mjs?url';
import { useCallback, useMemo, useState } from 'react';
import { Document, Page, pdfjs } from 'react-pdf';
import 'react-pdf/dist/Page/AnnotationLayer.css';
import 'react-pdf/dist/Page/TextLayer.css';

pdfjs.GlobalWorkerOptions.workerSrc = pdfWorkerUrl;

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
    const [numPages, setNumPages] = useState(0);
    const [pageNumber, setPageNumber] = useState(1);
    const [scale, setScale] = useState(1.2);
    const [showHeaderCorrectionSheet, setShowHeaderCorrectionSheet] = useState(false);
    const [showQuickCorrectionSheet, setShowQuickCorrectionSheet] = useState(false);
    const [showAllViewersDialog, setShowAllViewersDialog] = useState(false);

    const correctionRole = auth.role || auth.user?.role;
    const canCorrectDocuments =
        correctionRole === UserRole.ADMIN ||
        correctionRole === UserRole.BAC_CHAIRMAN ||
        correctionRole === UserRole.BAC_SECRETARIAT;
    const StageIcon = getStageIcon(document.stage);
    const StatusIcon = getStatusIcon(document.current_status ?? '');
    const phaseLabel = truncateAtWord(document.phase_display_name, 20);
    const stageLabel = truncateAtWord(document.stage_display, 20);
    const statusLabel = truncateAtWord(document.current_status ? formatStatus(document.current_status) : '', 16);
    const documentTypeLabel = truncateAtWord(document.document_type_display, 18);

    // Keep the file config stable so react-pdf doesn't refetch it on every render.
    const fileConfig = useMemo(() => ({ url: pdfUrl, withCredentials: true }), [pdfUrl]);

    const onDocumentLoadSuccess = useCallback(({ numPages }: { numPages: number }) => {
        setNumPages(numPages);
        setPageNumber(1);
        setPdfLoading(false);
        setPdfError(false);
    }, []);

    const onDocumentLoadError = useCallback(() => {
        setPdfLoading(false);
        setPdfError(true);
    }, []);

    const goToPrevPage = () => setPageNumber((prev) => Math.max(prev - 1, 1));
    const goToNextPage = () => setPageNumber((prev) => Math.min(prev + 1, numPages));
    const zoomIn = () => setScale((prev) => Math.min(prev + 0.2, 3.0));
    const zoomOut = () => setScale((prev) => Math.max(prev - 0.2, 0.4));

    return (
        <AppLayout breadcrumbs={breadcrumbs}>
            <Head title={`PDF Viewer - ${document.document_type_display}`} />
            <div className="from-background to-muted/20 flex flex-1 flex-col gap-4 rounded-xl bg-linear-to-b p-4 sm:gap-6 sm:p-6">
                <Card className="border-sidebar-border/70 dark:border-sidebar-border shadow-md">
                    <CardContent className="p-4 sm:p-6">
                        <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                            <div className="min-w-0 flex-1">
                                <h1 className="text-primary truncate text-xl font-bold sm:text-2xl">
                                    {document.document_type_display}
                                </h1>
                                <p className="text-muted-foreground mt-1 truncate text-xs sm:text-sm">
                                    {document.procurement_title}
                                </p>
                                <div className="mt-2 flex flex-wrap items-center gap-1.5 sm:gap-2">
                                    {document.phase_display_name && (
                                        <Badge
                                            variant="secondary"
                                            className="max-w-40 sm:max-w-none text-xs font-medium"
                                            title={phaseLabel.title}
                                        >
                                            {phaseLabel.label}
                                        </Badge>
                                    )}
                                    <Badge
                                        variant="outline"
                                        className="max-w-40 sm:max-w-none flex items-center gap-1 text-xs sm:gap-1.5"
                                        title={stageLabel.title}
                                    >
                                        <StageIcon />
                                        {stageLabel.label}
                                    </Badge>
                                    {document.current_status && (
                                        <Badge
                                            variant="outline"
                                            className={cn(
                                                'max-w-40 sm:max-w-none flex items-center gap-1 px-2 py-1 text-xs sm:gap-1.5 sm:px-3',
                                                getStatusBadgeColor(document.current_status),
                                            )}
                                            title={statusLabel.title}
                                        >
                                            <StatusIcon />
                                            {statusLabel.label}
                                        </Badge>
                                    )}
                                </div>
                            </div>
                            <div className="flex flex-wrap items-center gap-2">
                                <Badge variant="outline" className="flex items-center gap-1 text-xs">
                                    <Eye className="h-3.5 w-3.5" />
                                    <span className="hidden sm:inline">{viewStats.total_views} views</span>
                                    <span className="sm:hidden">{viewStats.total_views}</span>
                                </Badge>
                                <Badge variant="outline" className="flex items-center gap-1 text-xs">
                                    <Users className="h-3.5 w-3.5" />
                                    <span className="hidden sm:inline">{viewStats.unique_viewers} unique</span>
                                    <span className="sm:hidden">{viewStats.unique_viewers}</span>
                                </Badge>
                                {pdfError && (
                                    <Badge variant="destructive" className="flex items-center gap-1 text-xs">
                                        <FileText className="h-3.5 w-3.5" />
                                        <span className="hidden sm:inline">PDF Blocked</span>
                                        <span className="sm:hidden">Blocked</span>
                                    </Badge>
                                )}
                                {canCorrectDocuments && (
                                    <Button
                                        variant="outline"
                                        size="sm"
                                        className="text-muted-foreground hover:bg-muted/50 border-amber-200 text-xs"
                                        onClick={() => setShowHeaderCorrectionSheet(true)}
                                    >
                                        <AlertTriangle className="mr-1 h-3 w-3 sm:mr-2 sm:h-4 sm:w-4" />
                                        <span className="hidden sm:inline">Correct Document</span>
                                        <span className="sm:hidden">Correct</span>
                                    </Button>
                                )}
                                <Button
                                    variant="outline"
                                    size="sm"
                                    className="text-xs"
                                    nativeButton={false}
                                    render={<a href={pdfUrl} target="_blank" rel="noopener noreferrer" />}
                                >
                                    <Eye className="mr-1 h-3 w-3 sm:mr-2 sm:h-4 sm:w-4" />
                                    <span className="hidden sm:inline">Open in Tab</span>
                                    <span className="sm:hidden">Open</span>
                                </Button>
                                <Button
                                    size="sm"
                                    className="text-xs"
                                    nativeButton={false}
                                    render={<a href={pdfUrl} download />}
                                >
                                    <Download className="mr-1 h-3 w-3 sm:mr-2 sm:h-4 sm:w-4" />
                                    Download
                                </Button>
                            </div>
                        </div>

                        {/* Document Correction Sheet */}
                        {canCorrectDocuments && document.hash && (
                            <DocumentCorrectionSheet
                                open={showHeaderCorrectionSheet}
                                onOpenChange={setShowHeaderCorrectionSheet}
                                documentId={document.blockchain_txid || document.id || document.pr_number}
                                pr_number={document.pr_number}
                                procurementTitle={document.procurement_title}
                                originalDocumentHash={document.hash}
                                originalTxid={document.blockchain_txid}
                            />
                        )}
                    </CardContent>
                </Card>
                <div className="grid grid-cols-1 gap-4 sm:gap-6 lg:grid-cols-3">
                    <div className="order-2 lg:order-1 lg:col-span-2">
                        <div className="border-sidebar-border/70 dark:border-sidebar-border bg-background relative flex flex-col overflow-hidden rounded-lg border shadow-md">
                            {/* Toolbar */}
                            {!pdfLoading && !pdfError && numPages > 0 && (
                                <div className="bg-muted/50 flex flex-col gap-1.5 border-b px-3 py-1.5 sm:flex-row sm:items-center sm:justify-between sm:gap-2 sm:px-4 sm:py-2">
                                    <div className="flex items-center gap-1 sm:gap-2">
                                        <Button
                                            variant="ghost"
                                            size="icon"
                                            className="h-7 w-7 sm:h-8 sm:w-8"
                                            onClick={goToPrevPage}
                                            disabled={pageNumber <= 1}
                                        >
                                            <ChevronLeft className="h-3.5 w-3.5 sm:h-4 sm:w-4" />
                                        </Button>
                                        <span className="text-muted-foreground min-w-15 text-center text-xs sm:text-sm">
                                            {pageNumber} / {numPages}
                                        </span>
                                        <Button
                                            variant="ghost"
                                            size="icon"
                                            className="h-7 w-7 sm:h-8 sm:w-8"
                                            onClick={goToNextPage}
                                            disabled={pageNumber >= numPages}
                                        >
                                            <ChevronRight className="h-3.5 w-3.5 sm:h-4 sm:w-4" />
                                        </Button>
                                    </div>

                                    <div className="flex items-center gap-1 sm:gap-2">
                                        <Button
                                            variant="ghost"
                                            size="icon"
                                            className="h-7 w-7 sm:h-8 sm:w-8"
                                            onClick={zoomOut}
                                            disabled={scale <= 0.4}
                                        >
                                            <ZoomOut className="h-3.5 w-3.5 sm:h-4 sm:w-4" />
                                        </Button>
                                        <span className="text-muted-foreground min-w-10 text-center text-xs sm:text-sm">
                                            {Math.round(scale * 100)}%
                                        </span>
                                        <Button
                                            variant="ghost"
                                            size="icon"
                                            className="h-7 w-7 sm:h-8 sm:w-8"
                                            onClick={zoomIn}
                                            disabled={scale >= 3.0}
                                        >
                                            <ZoomIn className="h-3.5 w-3.5 sm:h-4 sm:w-4" />
                                        </Button>
                                    </div>

                                    <div className="flex items-center gap-1 sm:gap-2">
                                        <Button
                                            variant="ghost"
                                            size="sm"
                                            className="h-7 text-xs sm:h-8"
                                            nativeButton={false}
                                            render={<a href={pdfUrl} target="_blank" rel="noopener noreferrer" />}
                                        >
                                            <Eye className="mr-1 h-3 w-3 sm:h-3.5 sm:w-3.5" />
                                            <span className="hidden sm:inline">Open</span>
                                        </Button>
                                        <Button
                                            variant="ghost"
                                            size="sm"
                                            className="h-7 text-xs sm:h-8"
                                            nativeButton={false}
                                            render={<a href={pdfUrl} download />}
                                        >
                                            <Download className="mr-1 h-3 w-3 sm:h-3.5 sm:w-3.5" />
                                            <span className="hidden sm:inline">Download</span>
                                        </Button>
                                    </div>
                                </div>
                            )}

                            {/* PDF Content */}
                            <div
                                className="flex-1 overflow-auto"
                                style={{ height: 800, maxHeight: 'calc(100dvh - 200px)' }}
                            >
                                {pdfError ? (
                                    <div
                                        className="bg-muted flex h-full items-center justify-center"
                                        style={{ minHeight: '500px' }}
                                    >
                                        <div className="max-w-md p-6 text-center sm:p-8">
                                            <FileText className="text-muted-foreground mx-auto mb-4 h-12 w-12 sm:h-16 sm:w-16" />
                                            <h3 className="text-primary mb-2 text-base font-semibold sm:text-lg">
                                                PDF Viewer Error
                                            </h3>
                                            <p className="text-muted-foreground mb-4 text-xs sm:mb-6 sm:text-sm">
                                                Unable to display the PDF in the browser. You can view the document
                                                using the options below.
                                            </p>
                                            <div className="flex flex-col gap-2 sm:flex">
                                                <Button
                                                    className="w-full text-xs sm:text-sm"
                                                    nativeButton={false}
                                                    render={
                                                        <a href={pdfUrl} target="_blank" rel="noopener noreferrer" />
                                                    }
                                                >
                                                    <Eye className="mr-2 h-3 w-3 sm:h-4 sm:w-4" />
                                                    Open PDF in New Tab
                                                </Button>
                                                <Button
                                                    variant="outline"
                                                    className="w-full text-xs sm:text-sm"
                                                    nativeButton={false}
                                                    render={<a href={pdfUrl} download />}
                                                >
                                                    <Download className="mr-2 h-3 w-3 sm:h-4 sm:w-4" />
                                                    Download PDF
                                                </Button>
                                            </div>
                                        </div>
                                    </div>
                                ) : (
                                    <div className="flex min-w-0 justify-center overflow-x-auto py-4">
                                        {pdfLoading && (
                                            <div
                                                className="flex h-full items-center justify-center"
                                                style={{ minHeight: '500px' }}
                                            >
                                                <div className="text-center">
                                                    <Spinner className="text-primary mx-auto mb-4 size-10 sm:size-12" />
                                                    <p className="text-primary text-base font-medium sm:text-lg">
                                                        Loading PDF...
                                                    </p>
                                                    <p className="text-muted-foreground mt-2 text-xs sm:text-sm">
                                                        Please wait while the document loads
                                                    </p>
                                                </div>
                                            </div>
                                        )}
                                        <Document
                                            file={fileConfig}
                                            onLoadSuccess={onDocumentLoadSuccess}
                                            onLoadError={onDocumentLoadError}
                                            loading=""
                                        >
                                            {!pdfLoading && (
                                                <Page
                                                    pageNumber={pageNumber}
                                                    scale={scale}
                                                    renderTextLayer={true}
                                                    renderAnnotationLayer={true}
                                                    className="react-pdf__page"
                                                />
                                            )}
                                        </Document>
                                    </div>
                                )}
                            </div>
                        </div>
                    </div>
                    <div className="order-1 flex flex-col gap-4 sm:gap-6 lg:order-2">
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
                        <Card className="border-sidebar-border/70 dark:border-sidebar-border shadow-md">
                            <CardHeader>
                                <CardTitle className="flex items-center gap-2 text-base sm:text-lg">
                                    <FileText />
                                    Document Information
                                </CardTitle>
                                <CardDescription className="text-xs sm:text-sm">
                                    Complete details about this document
                                </CardDescription>
                            </CardHeader>
                            <CardContent className="flex flex-col gap-4">
                                <div className="flex flex-col gap-3">
                                    <div className="flex items-start justify-between gap-2">
                                        <span className="text-muted-foreground flex items-center gap-1.5 text-xs sm:text-sm">
                                            <Hash className="h-3 w-3 sm:h-3.5 sm:w-3.5" />
                                            Procurement ID:
                                        </span>
                                        <span className="bg-muted rounded px-2 py-1 font-mono text-xs font-medium sm:text-sm">
                                            {document.pr_number}
                                        </span>
                                    </div>

                                    <div className="flex items-start justify-between gap-2">
                                        <span className="text-muted-foreground flex items-center gap-1.5 text-xs sm:text-sm">
                                            <Building2 className="h-3 w-3 sm:h-3.5 sm:w-3.5" />
                                            Procurement Title:
                                        </span>
                                        <span className="max-w-35 truncate text-right text-xs font-medium sm:max-w-50 sm:text-sm">
                                            {document.procurement_title}
                                        </span>
                                    </div>

                                    <div className="flex items-center justify-between gap-2">
                                        <span className="text-muted-foreground flex items-center gap-1.5 text-xs sm:text-sm">
                                            <FileText className="h-3 w-3 sm:h-3.5 sm:w-3.5" />
                                            Document Type:
                                        </span>
                                        <Badge
                                            variant="secondary"
                                            className="max-w-40 sm:max-w-none text-xs font-medium"
                                            title={documentTypeLabel.title}
                                        >
                                            {documentTypeLabel.label}
                                        </Badge>
                                    </div>

                                    <div className="flex items-center justify-between gap-2">
                                        <span className="text-muted-foreground flex items-center gap-1.5 text-xs sm:text-sm">
                                            <Target className="h-3 w-3 sm:h-3.5 sm:w-3.5" />
                                            Current Stage:
                                        </span>
                                        <Badge
                                            variant="outline"
                                            className="max-w-40 sm:max-w-none flex items-center gap-1 text-xs sm:gap-1.5"
                                            title={stageLabel.title}
                                        >
                                            <StageIcon />
                                            {stageLabel.label}
                                        </Badge>
                                    </div>

                                    {document.phase && (
                                        <div className="flex items-center justify-between gap-2">
                                            <span className="text-muted-foreground flex items-center gap-1.5 text-xs sm:text-sm">
                                                <Target className="h-3 w-3 sm:h-3.5 sm:w-3.5" />
                                                Current Phase:
                                            </span>
                                            <Badge
                                                variant="secondary"
                                                className="max-w-40 sm:max-w-none text-xs font-medium"
                                                title={phaseLabel.title}
                                            >
                                                {phaseLabel.label}
                                            </Badge>
                                        </div>
                                    )}

                                    {document.current_status && (
                                        <div className="flex items-center justify-between gap-2">
                                            <span className="text-muted-foreground flex items-center gap-1.5 text-xs sm:text-sm">
                                                <Activity className="h-3 w-3 sm:h-3.5 sm:w-3.5" />
                                                Procurement Status:
                                            </span>
                                            <Badge
                                                variant="outline"
                                                className={cn(
                                                    'flex items-center gap-1 text-xs sm:gap-1.5',
                                                    getStatusBadgeColor(document.current_status),
                                                )}
                                            >
                                                {<StatusIcon className="h-3 w-3 sm:h-3.5 sm:w-3.5" />}
                                                {formatStatus(document.current_status)}
                                            </Badge>
                                        </div>
                                    )}

                                    {document.status_timestamp && (
                                        <div className="flex items-start justify-between gap-2">
                                            <span className="text-muted-foreground flex items-center gap-1.5 text-xs sm:text-sm">
                                                <Clock className="h-3 w-3 sm:h-3.5 sm:w-3.5" />
                                                Status Updated:
                                            </span>
                                            <div className="text-right">
                                                <span className="text-xs font-medium sm:text-sm">
                                                    {formatTimestamp(document.status_timestamp).date}
                                                </span>
                                                <p className="text-muted-foreground text-xs">
                                                    {formatTimestamp(document.status_timestamp).time} (
                                                    {formatTimestamp(document.status_timestamp).relative})
                                                </p>
                                            </div>
                                        </div>
                                    )}
                                </div>

                                <div className="border-t pt-3">
                                    <h4 className="text-primary mb-3 text-xs font-medium sm:text-sm">File Details</h4>
                                    <div className="flex flex-col gap-3">
                                        <div className="flex items-center justify-between gap-2">
                                            <span className="text-muted-foreground flex items-center gap-1.5 text-xs sm:text-sm">
                                                <HardDrive className="h-3 w-3 sm:h-3.5 sm:w-3.5" />
                                                File Size:
                                            </span>
                                            <span className="text-xs font-medium sm:text-sm">
                                                {document.file_size && document.file_size > 0
                                                    ? formatFileSize(document.file_size)
                                                    : 'N/A'}
                                            </span>
                                        </div>
                                        <div className="flex items-center justify-between gap-2">
                                            <span className="text-muted-foreground flex items-center gap-1.5 text-xs sm:text-sm">
                                                <Globe className="h-3 w-3 sm:h-3.5 sm:w-3.5" />
                                                File Key:
                                            </span>
                                            <Tooltip>
                                                <TooltipTrigger
                                                    render={
                                                        <span className="bg-muted max-w-25 cursor-help truncate rounded px-2 py-1 font-mono text-xs sm:max-w-45">
                                                            {fileKey}
                                                        </span>
                                                    }
                                                />
                                                <TooltipContent className="max-w-md">
                                                    <p className="font-mono text-xs break-all">{fileKey}</p>
                                                </TooltipContent>
                                            </Tooltip>
                                        </div>
                                    </div>
                                </div>

                                <div className="border-t pt-3">
                                    <h4 className="text-primary mb-3 text-xs font-medium sm:text-sm">
                                        Blockchain & Security
                                    </h4>
                                    <div className="flex flex-col gap-3">
                                        <div className="flex items-start justify-between gap-2">
                                            <span className="text-muted-foreground flex items-center gap-1.5 text-xs sm:text-sm">
                                                <Shield className="h-3 w-3 sm:h-3.5 sm:w-3.5" />
                                                Document Hash:
                                            </span>
                                            <div className="min-w-0 text-right">
                                                {document.hash && document.hash.trim() !== '' ? (
                                                    <>
                                                        <Tooltip>
                                                            <TooltipTrigger
                                                                render={
                                                                    <span className="bg-muted text-muted-foreground block max-w-30 cursor-help truncate rounded px-2 py-1 font-mono text-xs sm:max-w-none">
                                                                        {formatUserAddress(document.hash)}
                                                                    </span>
                                                                }
                                                            />
                                                            <TooltipContent className="max-w-md">
                                                                <p className="font-mono text-xs break-all">
                                                                    {document.hash}
                                                                </p>
                                                            </TooltipContent>
                                                        </Tooltip>
                                                        <p className="text-muted-foreground mt-1 text-xs">
                                                            Blockchain verified
                                                        </p>
                                                    </>
                                                ) : (
                                                    <>
                                                        <span className="bg-muted text-muted-foreground rounded px-2 py-1 font-mono text-xs">
                                                            Not available
                                                        </span>
                                                        <p className="text-muted-foreground mt-1 text-xs">
                                                            No blockchain data
                                                        </p>
                                                    </>
                                                )}
                                            </div>
                                        </div>

                                        <div className="flex items-start justify-between gap-2">
                                            <span className="text-muted-foreground flex items-center gap-1.5 text-xs sm:text-sm">
                                                <CalendarDays className="h-3 w-3 sm:h-3.5 sm:w-3.5" />
                                                Created:
                                            </span>
                                            <div className="text-right">
                                                <span className="text-xs font-medium sm:text-sm">
                                                    {formatTimestamp(document.timestamp).date}
                                                </span>
                                                <p className="text-muted-foreground text-xs">
                                                    {formatTimestamp(document.timestamp).time} •{' '}
                                                    {formatTimestamp(document.timestamp).relative}
                                                </p>
                                            </div>
                                        </div>
                                    </div>
                                </div>

                                <div className="border-t pt-3">
                                    <h4 className="text-primary mb-3 text-xs font-medium sm:text-sm">
                                        Viewing Statistics
                                    </h4>
                                    <div className="flex flex-col gap-3">
                                        <div className="flex items-center justify-between gap-2">
                                            <span className="text-muted-foreground flex items-center gap-1.5 text-xs sm:text-sm">
                                                <Eye className="h-3 w-3 sm:h-3.5 sm:w-3.5" />
                                                Total Views:
                                            </span>
                                            <span className="text-primary text-xs font-bold sm:text-sm">
                                                {viewStats.total_views}
                                            </span>
                                        </div>

                                        <div className="flex items-center justify-between gap-2">
                                            <span className="text-muted-foreground flex items-center gap-1.5 text-xs sm:text-sm">
                                                <Users className="h-3 w-3 sm:h-3.5 sm:w-3.5" />
                                                Unique Viewers:
                                            </span>
                                            <span className="text-success text-xs font-bold sm:text-sm">
                                                {viewStats.unique_viewers}
                                            </span>
                                        </div>

                                        <div className="flex items-center justify-between gap-2">
                                            <span className="text-muted-foreground text-xs sm:text-sm">
                                                First Viewed:
                                            </span>
                                            <span className="text-xs font-medium sm:text-sm">
                                                {viewStats.first_viewed || 'Never'}
                                            </span>
                                        </div>

                                        <div className="flex items-center justify-between gap-2">
                                            <span className="text-muted-foreground text-xs sm:text-sm">
                                                Last Viewed:
                                            </span>
                                            <span className="text-xs font-medium sm:text-sm">
                                                {viewStats.last_viewed || 'Never'}
                                            </span>
                                        </div>

                                        <div className="flex items-center justify-between gap-2">
                                            <span className="text-muted-foreground flex items-center gap-1.5 text-xs sm:text-sm">
                                                <Clock className="h-3 w-3 sm:h-3.5 sm:w-3.5" />
                                                Current Session:
                                            </span>
                                            <span className="text-warning text-xs font-medium sm:text-sm">Active</span>
                                        </div>
                                    </div>
                                </div>

                                {/* Correction Button */}
                                {canCorrectDocuments && (
                                    <div className="flex flex-col gap-3 border-t pt-4">
                                        <div className="grid grid-cols-1 gap-2">
                                            <Button
                                                variant="outline"
                                                className="text-muted-foreground hover:bg-muted/50 border-amber-200"
                                                onClick={() => setShowQuickCorrectionSheet(true)}
                                            >
                                                <AlertTriangle />
                                                Quick Correct
                                            </Button>
                                        </div>
                                        <p className="text-muted-foreground text-center text-xs">
                                            Submit corrections while maintaining blockchain immutability
                                        </p>
                                    </div>
                                )}
                            </CardContent>

                            {/* Document Correction Sheet */}
                            {canCorrectDocuments && (
                                <DocumentCorrectionSheet
                                    open={showQuickCorrectionSheet}
                                    onOpenChange={setShowQuickCorrectionSheet}
                                    documentId={document.blockchain_txid || document.id || ''}
                                    pr_number={document.pr_number}
                                    procurementTitle={document.procurement_title}
                                    originalDocumentHash={document.hash || ''}
                                    originalTxid={document.blockchain_txid}
                                />
                            )}
                        </Card>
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
                        <Card className="border-sidebar-border/70 dark:border-sidebar-border shadow-md">
                            <CardHeader>
                                <div className="flex items-center justify-between">
                                    <div>
                                        <CardTitle className="flex items-center gap-2 text-base sm:text-lg">
                                            <Clock />
                                            Recent Viewers
                                        </CardTitle>
                                        <CardDescription className="text-xs sm:text-sm">
                                            Last {Math.min(recentViews.length, 10)} of {recentViews.length} viewers
                                        </CardDescription>
                                    </div>
                                    {recentViews.length > 10 && (
                                        <Sheet open={showAllViewersDialog} onOpenChange={setShowAllViewersDialog}>
                                            <SheetTrigger
                                                render={<Button variant="outline" size="sm" className="text-xs" />}
                                            >
                                                <span className="hidden sm:inline">
                                                    View All ({recentViews.length})
                                                </span>
                                                <span className="sm:hidden">All ({recentViews.length})</span>
                                            </SheetTrigger>
                                            <SheetContent side="right" className="w-full sm:max-w-2xl">
                                                <SheetHeader>
                                                    <SheetTitle className="flex items-center gap-2">
                                                        <Users />
                                                        All Document Viewers
                                                    </SheetTitle>
                                                    <SheetDescription>
                                                        Complete list of {recentViews.length} users who have viewed this
                                                        document
                                                    </SheetDescription>
                                                </SheetHeader>
                                                <ScrollArea className="mt-6 h-[calc(100vh-120px)]">
                                                    <div className="flex flex-col gap-3 pr-4">
                                                        {recentViews.map((view, index) => (
                                                            <div
                                                                key={view.id}
                                                                className="bg-card hover:bg-accent/50 flex min-w-0 items-center justify-between gap-3 rounded-lg border p-3 transition-colors"
                                                            >
                                                                <div className="flex min-w-0 items-center gap-3">
                                                                    <div className="flex shrink-0 items-center gap-2">
                                                                        <span className="text-muted-foreground bg-muted rounded px-2 py-1 font-mono text-xs">
                                                                            #{index + 1}
                                                                        </span>
                                                                        <Avatar className="h-8 w-8">
                                                                            <AvatarFallback>
                                                                                {view.user.name.charAt(0).toUpperCase()}
                                                                            </AvatarFallback>
                                                                        </Avatar>
                                                                    </div>
                                                                    <div className="min-w-0">
                                                                        <div className="flex flex-wrap items-center gap-2">
                                                                            <span className="truncate text-sm font-medium">
                                                                                {view.user.name}
                                                                            </span>
                                                                            <Badge
                                                                                variant="secondary"
                                                                                className={cn(
                                                                                    'shrink-0 text-xs',
                                                                                    getRoleBadgeColor(view.user.role),
                                                                                )}
                                                                            >
                                                                                {formatRole(view.user.role)}
                                                                            </Badge>
                                                                        </div>
                                                                        <div className="text-muted-foreground flex flex-wrap items-center gap-2 text-xs">
                                                                            <span className="shrink-0">
                                                                                {view.viewed_at_human}
                                                                            </span>
                                                                            {view.user_address && (
                                                                                <>
                                                                                    <span className="hidden sm:inline">
                                                                                        •
                                                                                    </span>
                                                                                    <span className="bg-muted text-muted-foreground hidden shrink-0 truncate rounded px-1 py-0.5 font-mono text-xs sm:inline">
                                                                                        <Shield className="mr-0.5 inline h-3 w-3" />
                                                                                        {formatUserAddress(
                                                                                            view.user_address,
                                                                                        )}
                                                                                    </span>
                                                                                </>
                                                                            )}
                                                                            <span className="hidden sm:inline">•</span>
                                                                            <span className="hidden shrink-0 items-center gap-1 sm:flex">
                                                                                <Globe />
                                                                                {view.ip_address}
                                                                            </span>
                                                                        </div>
                                                                    </div>
                                                                </div>
                                                            </div>
                                                        ))}
                                                    </div>
                                                </ScrollArea>
                                            </SheetContent>
                                        </Sheet>
                                    )}
                                </div>
                            </CardHeader>
                            <CardContent>
                                <ScrollArea className="h-48 sm:h-64">
                                    <div className="flex flex-col gap-3 sm:flex">
                                        {recentViews.slice(0, 10).map((view) => (
                                            <div
                                                key={view.id}
                                                className="flex items-center justify-between gap-2 rounded-lg border p-2"
                                            >
                                                <div className="flex min-w-0 items-center gap-2 sm:gap-3">
                                                    <Avatar className="h-7 w-7 shrink-0 sm:h-8 sm:w-8">
                                                        <AvatarFallback>
                                                            {view.user.name.charAt(0).toUpperCase()}
                                                        </AvatarFallback>
                                                    </Avatar>
                                                    <div className="min-w-0 flex-1">
                                                        <div className="flex items-center gap-1.5 sm:gap-2">
                                                            <span className="truncate text-xs font-medium sm:text-sm">
                                                                {view.user.name}
                                                            </span>
                                                            <Badge
                                                                variant="secondary"
                                                                className={cn(
                                                                    'shrink-0 text-xs',
                                                                    getRoleBadgeColor(view.user.role),
                                                                )}
                                                            >
                                                                {formatRole(view.user.role)}
                                                            </Badge>
                                                        </div>
                                                        <div className="text-muted-foreground flex flex-wrap items-center gap-1 text-xs sm:gap-2">
                                                            <span className="truncate">{view.viewed_at_human}</span>
                                                            {view.user_address && (
                                                                <>
                                                                    <span className="hidden sm:inline">•</span>
                                                                    <span className="bg-muted text-muted-foreground hidden truncate rounded px-1 py-0.5 font-mono text-xs sm:inline">
                                                                        {formatUserAddress(view.user_address)}
                                                                    </span>
                                                                </>
                                                            )}
                                                        </div>
                                                    </div>
                                                </div>
                                                <div className="text-muted-foreground hidden shrink-0 text-xs sm:block">
                                                    {view.ip_address}
                                                </div>
                                            </div>
                                        ))}
                                    </div>
                                </ScrollArea>
                                {recentViews.length > 10 && (
                                    <div className="mt-4 border-t pt-4">
                                        <Button
                                            variant="ghost"
                                            className="w-full text-xs sm:text-sm"
                                            onClick={() => setShowAllViewersDialog(true)}
                                        >
                                            View All {recentViews.length} Viewers
                                        </Button>
                                    </div>
                                )}
                            </CardContent>
                        </Card>
                    </div>
                </div>
            </div>
        </AppLayout>
    );
}
