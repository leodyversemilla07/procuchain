import { HeroCard } from '@/components/hero-card';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Progress } from '@/components/ui/progress';
import { Skeleton } from '@/components/ui/skeleton';
import { Spinner } from '@/components/ui/spinner';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from '@/components/ui/tooltip';
import {
    type VerificationPageProps,
    type VerificationStatusType,
    useVerificationReport,
} from '@/hooks/use-verification-report';
import AppLayout from '@/layouts/app-layout';
import { Head, Link } from '@inertiajs/react';
import { cn } from 'cn';
import { format, formatDistanceToNow } from 'date-fns';
import {
    AlertCircle,
    AlertTriangle,
    ArrowLeft,
    CheckCircle,
    ClipboardCheck,
    Clock,
    Download,
    FileCheck,
    FileText,
    FileWarning,
    Hash,
    Info,
    Link2,
    Printer,
    RefreshCw,
    Scale,
    ShieldCheck,
    XCircle,
} from 'lucide-react';

const statusConfig: Record<
    VerificationStatusType,
    { icon: typeof CheckCircle; color: string; bgColor: string; borderColor: string; label: string }
> = {
    verified: {
        icon: CheckCircle,
        color: 'text-primary dark:text-primary',
        bgColor: 'bg-primary/10 dark:bg-primary/10',
        borderColor: 'border-green-200 dark:border-green-800',
        label: 'Verified',
    },
    failed: {
        icon: XCircle,
        color: 'text-destructive dark:text-destructive',
        bgColor: 'bg-destructive/10 dark:bg-destructive/10',
        borderColor: 'border-red-200 dark:border-red-800',
        label: 'Failed',
    },
    pending: {
        icon: Clock,
        color: 'text-muted-foreground dark:text-muted-foreground',
        bgColor: 'bg-muted/50 dark:bg-muted/50',
        borderColor: 'border-yellow-200 dark:border-yellow-800',
        label: 'Pending',
    },
    not_verified: {
        icon: AlertCircle,
        color: 'text-muted-foreground dark:text-muted-foreground',
        bgColor: 'bg-muted/50 dark:bg-muted',
        borderColor: 'border-border dark:border-gray-700',
        label: 'Not Verified',
    },
    warnings: {
        icon: AlertTriangle,
        color: 'text-muted-foreground dark:text-muted-foreground',
        bgColor: 'bg-muted/50 dark:bg-muted/50',
        borderColor: 'border-amber-200 dark:border-amber-800',
        label: 'Warnings',
    },
};

function shortenHash(hash: string | null, length: number = 8): string {
    if (!hash) return 'N/A';
    if (hash.length <= length * 2) return hash;
    return `${hash.substring(0, length)}...${hash.substring(hash.length - length)}`;
}

interface SummaryCardProps {
    title: string;
    value: string | number;
    subtitle?: string;
    isValid: boolean;
    icon: React.ComponentType<{ className?: string }>;
    tooltipText?: string;
    showProgress?: boolean;
    progressValue?: number;
}

// =============================================================================
// SummaryCard Component
// =============================================================================

function SummaryCard({
    title,
    value,
    subtitle,
    isValid,
    icon: Icon,
    tooltipText,
    showProgress,
    progressValue,
}: SummaryCardProps) {
    const content = (
        <Card
            className={cn(
                'transition-all hover:shadow-md',
                isValid
                    ? 'hover:border-green-300 dark:hover:border-green-700'
                    : 'hover:border-amber-300 dark:hover:border-amber-700',
            )}
        >
            <CardContent className="p-3 pt-4 sm:px-6 sm:pt-6 sm:pb-4">
                <div className="flex items-start justify-between gap-2">
                    <div className="flex min-w-0 flex-1 flex-col gap-0.5 gap-1 sm:flex">
                        <p className="text-muted-foreground truncate text-xs font-medium sm:text-sm">{title}</p>
                        <p
                            className={cn(
                                'text-xl font-bold tabular-nums sm:text-2xl',
                                isValid ? 'text-foreground' : 'text-muted-foreground dark:text-muted-foreground',
                            )}
                        >
                            {value}
                        </p>
                        {subtitle && (
                            <p className="text-muted-foreground truncate text-[10px] sm:text-xs">{subtitle}</p>
                        )}
                        {showProgress && progressValue !== undefined && (
                            <Progress
                                value={progressValue}
                                className="mt-1.5 h-1 sm:mt-2 sm:h-1.5"
                                aria-label={`${title}: ${progressValue}%`}
                            />
                        )}
                    </div>
                    <div
                        className={cn(
                            'shrink-0 rounded-full p-1.5 sm:p-2.5',
                            isValid ? 'bg-primary/20 dark:bg-primary/20/50' : 'bg-muted dark:bg-muted/50',
                        )}
                    >
                        <Icon
                            className={cn(
                                'h-4 w-4 sm:h-5 sm:w-5',
                                isValid
                                    ? 'text-primary dark:text-primary'
                                    : 'text-muted-foreground dark:text-muted-foreground',
                            )}
                        />
                    </div>
                </div>
            </CardContent>
        </Card>
    );

    if (tooltipText) {
        return (
            <Tooltip>
                <TooltipTrigger render={content} />
                <TooltipContent side="bottom" className="max-w-xs">
                    <p>{tooltipText}</p>
                </TooltipContent>
            </Tooltip>
        );
    }

    return content;
}

export default function VerificationPage(props: VerificationPageProps) {
    const {
        displayPrNumber,
        handleExport,
        handleRefresh,
        overallStatus,
        hasIssues,
        allValid,
        getRoleBasedUrl,
        report,
    } = useVerificationReport(props);

    // Loading skeleton when report is not available
    if (!report) {
        return (
            <AppLayout>
                <Head title={`Verification Report - ${displayPrNumber}`} />
                <div className="flex h-full flex-1 flex-col p-3 sm:p-4 md:p-6 lg:p-8">
                    <div className="mb-6">
                        <Button
                            variant="ghost"
                            size="sm"
                            nativeButton={false}
                            render={<Link href={getRoleBasedUrl(`/procurements-list/${displayPrNumber}`)} />}
                        >
                            <ArrowLeft data-icon="inline-start" />
                            Back to Procurement
                        </Button>
                    </div>
                    <div className="flex flex-col gap-6">
                        <div className="rounded-lg border p-6">
                            <div className="flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
                                <div className="flex flex-col gap-2">
                                    <Skeleton className="h-8 w-64" />
                                    <Skeleton className="h-4 w-48" />
                                </div>
                                <Skeleton className="h-10 w-32" />
                            </div>
                        </div>
                        <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                            {[...Array(4)].map((_, i) => (
                                <div key={i} className="rounded-lg border p-6">
                                    <div className="flex items-center justify-between">
                                        <div className="flex flex-col gap-2">
                                            <Skeleton className="h-4 w-24" />
                                            <Skeleton className="h-8 w-16" />
                                        </div>
                                        <Skeleton className="h-10 w-10 rounded-full" />
                                    </div>
                                </div>
                            ))}
                        </div>
                        <div className="flex flex-col gap-4">
                            <Skeleton className="h-10 w-full" />
                            <Skeleton className="h-64 w-full rounded-lg" />
                        </div>
                    </div>
                    <div className="flex items-center justify-center py-8">
                        <div className="text-muted-foreground flex items-center gap-3">
                            <Spinner />
                            <span>Loading verification report...</span>
                        </div>
                    </div>
                </div>
            </AppLayout>
        );
    }

    const verificationStatus = statusConfig[overallStatus];
    const VerificationIcon = verificationStatus.icon;
    const {
        integrity_results: integrityResults,
        completeness_result: completeness,
        cross_reference_result: crossReference,
        compliance_result: compliance,
    } = report;
    const validIntegrityCount = integrityResults.filter((r) => r.is_valid).length;
    const invalidIntegrityCount = integrityResults.length - validIntegrityCount;
    const progressColor =
        completeness.completion_percentage === 100
            ? 'bg-primary/100'
            : completeness.completion_percentage >= 50
              ? 'bg-muted/500'
              : 'bg-destructive/100';
    const hasChecks = crossReference.pr_number_checks.length > 0;
    const matchCount = crossReference.pr_number_checks.filter((c) => c.matches).length;
    const mismatchCount = crossReference.pr_number_checks.length - matchCount;
    const requiredDocs = compliance.document_type_checks.filter((c) => c.is_required);
    const optionalDocs = compliance.document_type_checks.filter((c) => !c.is_required);
    const validComplianceCount = compliance.document_type_checks.filter((c) => c.valid).length;

    return (
        <AppLayout>
            <Head title={`Verification Report - ${displayPrNumber}`} />

            <div className="flex h-full flex-1 flex-col p-3 sm:p-4 md:p-6 lg:p-8 print:p-0">
                {/* Success Banner */}
                {allValid && (
                    <Alert className="mb-6 print:hidden">
                        <ShieldCheck />
                        <AlertTitle>Verification Successful</AlertTitle>
                        <AlertDescription>
                            All documents have passed integrity, completeness, cross-reference, and compliance checks.
                        </AlertDescription>
                    </Alert>
                )}

                {/* Error Banner */}
                {!allValid && report.summary.critical_issues > 0 && (
                    <Alert variant="destructive" className="mb-6 print:hidden">
                        <AlertCircle />
                        <AlertTitle>Verification Issues Detected</AlertTitle>
                        <AlertDescription>
                            {report.summary.critical_issues} critical issue
                            {report.summary.critical_issues !== 1 ? 's' : ''}
                            {report.summary.warnings > 0 &&
                                ` and ${report.summary.warnings} warning${report.summary.warnings !== 1 ? 's' : ''}`}{' '}
                            require attention before this procurement can proceed.
                        </AlertDescription>
                    </Alert>
                )}

                <div className="flex flex-col gap-6 print:gap-4">
                    {/* Header */}
                    <HeroCard
                        icon={allValid ? ShieldCheck : ClipboardCheck}
                        title="Verification Report"
                        description={
                            <span className="flex flex-wrap items-center gap-x-2 gap-y-1.5 text-sm">
                                <span className="text-foreground font-medium">PR: {report.pr_number}</span>
                                <span className="bg-border h-4 w-px" aria-hidden="true" />
                                {props.procurementStatus && (
                                    <>
                                        <Badge variant="secondary" className="text-[10px] font-normal sm:text-xs">
                                            {props.procurementStatus.phase_display_name}
                                        </Badge>
                                        <Badge variant="outline" className="text-[10px] font-normal sm:text-xs">
                                            {props.procurementStatus.stage_formatted}
                                        </Badge>
                                        <Badge variant="secondary" className="text-[10px] font-normal sm:text-xs">
                                            {props.procurementStatus.status_formatted ||
                                                props.procurementStatus.current_status}
                                        </Badge>
                                        <span className="bg-border hidden h-4 w-px sm:block" aria-hidden="true" />
                                    </>
                                )}
                                <Tooltip>
                                    <TooltipTrigger
                                        render={
                                            <span className="text-muted-foreground hidden cursor-help sm:inline">
                                                Generated{' '}
                                                {formatDistanceToNow(new Date(report.generated_at), {
                                                    addSuffix: true,
                                                })}
                                            </span>
                                        }
                                    />
                                    <TooltipContent>{format(new Date(report.generated_at), 'PPpp')}</TooltipContent>
                                </Tooltip>
                            </span>
                        }
                        className={cn(
                            'border-2 transition-colors',
                            allValid ? 'border-primary/30 bg-primary/5' : 'border-muted bg-muted/50',
                        )}
                        iconWrapperClassName={allValid ? 'bg-primary/10' : 'bg-muted'}
                        iconClassName={allValid ? 'text-primary' : 'text-muted-foreground'}
                        actions={
                            <div className="flex flex-col items-end gap-2 sm:flex-row sm:items-center">
                                <div
                                    className={cn(
                                        'inline-flex items-center gap-2 rounded-full border px-4 py-2',
                                        verificationStatus.bgColor,
                                        verificationStatus.borderColor,
                                    )}
                                >
                                    <VerificationIcon className={cn('size-6', verificationStatus.color)} />
                                    <span className={cn('font-medium', verificationStatus.color)}>
                                        {verificationStatus.label}
                                    </span>
                                    {report.generated_at && (
                                        <span className="text-muted-foreground">
                                            {formatDistanceToNow(new Date(report.generated_at), { addSuffix: true })}
                                        </span>
                                    )}
                                </div>
                                <div className="flex gap-1 print:hidden">
                                    <Tooltip>
                                        <TooltipTrigger
                                            render={
                                                <Button
                                                    variant="outline"
                                                    size="icon"
                                                    className="h-8 w-8 sm:h-9 sm:w-9"
                                                    onClick={() => window.print()}
                                                />
                                            }
                                        >
                                            <Printer className="h-3.5 w-3.5 sm:h-4 sm:w-4" />
                                            <span className="sr-only">Print report</span>
                                        </TooltipTrigger>
                                        <TooltipContent>Print Report</TooltipContent>
                                    </Tooltip>
                                    <Tooltip>
                                        <TooltipTrigger
                                            render={
                                                <Button
                                                    variant="outline"
                                                    size="icon"
                                                    className="h-8 w-8 sm:h-9 sm:w-9"
                                                    onClick={handleExport}
                                                />
                                            }
                                        >
                                            <Download className="h-3.5 w-3.5 sm:h-4 sm:w-4" />
                                            <span className="sr-only">Export report</span>
                                        </TooltipTrigger>
                                        <TooltipContent>Export as PDF</TooltipContent>
                                    </Tooltip>
                                    <Tooltip>
                                        <TooltipTrigger
                                            render={
                                                <Button
                                                    variant="outline"
                                                    size="sm"
                                                    onClick={handleRefresh}
                                                    className="h-8 gap-1.5 px-2 sm:h-9 sm:gap-2 sm:px-3"
                                                />
                                            }
                                        >
                                            <RefreshCw className="h-3.5 w-3.5 sm:h-4 sm:w-4" />
                                            <span className="hidden sm:inline">Refresh</span>
                                        </TooltipTrigger>
                                        <TooltipContent>Refresh Report</TooltipContent>
                                    </Tooltip>
                                </div>
                            </div>
                        }
                    />

                    {/* Summary Cards */}
                    <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                        <SummaryCard
                            title="Documents Verified"
                            value={report.summary.documents_verified}
                            subtitle={report.summary.integrity_valid ? 'All hashes match' : 'Hash mismatch detected'}
                            isValid={report.summary.integrity_valid}
                            icon={FileCheck}
                            tooltipText="Number of documents with verified blockchain integrity"
                        />
                        <SummaryCard
                            title="Completeness"
                            value={`${report.summary.completeness_percentage.toFixed(0)}%`}
                            subtitle={`${report.completeness_result.document_counts.uploaded}/${report.completeness_result.document_counts.required} documents`}
                            isValid={report.completeness_result.is_complete}
                            icon={FileText}
                            tooltipText="Percentage of required documents uploaded for this stage"
                            showProgress
                            progressValue={report.summary.completeness_percentage}
                        />
                        <SummaryCard
                            title="Cross-References"
                            value={report.summary.cross_references_consistent ? 'Valid' : 'Issues'}
                            subtitle={
                                report.summary.cross_references_consistent
                                    ? 'All references match'
                                    : 'Inconsistencies found'
                            }
                            isValid={report.summary.cross_references_consistent}
                            icon={Link2}
                            tooltipText="Validates PR numbers and amounts across all documents"
                        />
                        <SummaryCard
                            title="RA 12009"
                            value={report.summary.ra_12009_compliant ? 'Compliant' : 'Issues'}
                            subtitle={report.summary.ra_12009_compliant ? 'Meets NGPA requirements' : 'Review required'}
                            isValid={report.summary.ra_12009_compliant}
                            icon={Scale}
                            tooltipText="Compliance with Philippine Government Procurement Reform Act"
                        />
                    </div>

                    {/* Issues Summary */}
                    {hasIssues && (
                        <Card
                            className={cn(
                                'border-l-4 transition-all',
                                report.summary.critical_issues > 0
                                    ? 'border-destructive/30 border-l-destructive bg-destructive/5'
                                    : 'border-muted border-l-muted-foreground bg-muted/50',
                            )}
                        >
                            <CardContent className="p-3 sm:px-6 sm:py-4">
                                <div className="flex items-start gap-2.5 sm:gap-4">
                                    <div
                                        className={cn(
                                            'mt-0.5 shrink-0 rounded-full p-1.5 sm:p-2',
                                            report.summary.critical_issues > 0 ? 'bg-destructive/10' : 'bg-muted',
                                        )}
                                    >
                                        {report.summary.critical_issues > 0 ? (
                                            <XCircle className="text-destructive" />
                                        ) : (
                                            <AlertTriangle className="text-muted-foreground" />
                                        )}
                                    </div>
                                    <div className="flex min-w-0 flex-1 flex-col gap-0.5 sm:gap-1">
                                        <h4 className="text-sm font-semibold sm:text-base">
                                            {report.summary.critical_issues > 0
                                                ? 'Action Required'
                                                : 'Attention Needed'}
                                        </h4>
                                        <p className="text-muted-foreground text-xs sm:text-sm">
                                            {report.summary.critical_issues > 0 && (
                                                <span className="text-destructive font-medium">
                                                    {report.summary.critical_issues} critical issue
                                                    {report.summary.critical_issues !== 1 ? 's' : ''}
                                                </span>
                                            )}
                                            {report.summary.critical_issues > 0 &&
                                                report.summary.warnings > 0 &&
                                                ' and '}
                                            {report.summary.warnings > 0 && (
                                                <span className="text-muted-foreground font-medium">
                                                    {report.summary.warnings} warning
                                                    {report.summary.warnings !== 1 ? 's' : ''}
                                                </span>
                                            )}{' '}
                                            detected. Review the tabs below for details.
                                        </p>
                                    </div>
                                </div>
                            </CardContent>
                        </Card>
                    )}

                    {/* Detailed Results Tabs */}
                    <Tabs defaultValue="integrity" className="w-full">
                        <TabsList variant="line" className="w-full">
                            <TabsTrigger value="integrity">
                                <div className="relative">
                                    <FileCheck />
                                    {!report.summary.integrity_valid && (
                                        <span className="bg-destructive/100 absolute -top-0.5 -right-0.5 h-1.5 w-1.5 rounded-full sm:-top-1 sm:-right-1 sm:h-2 sm:w-2" />
                                    )}
                                </div>
                                <span className="hidden sm:inline">Integrity</span>
                            </TabsTrigger>
                            <TabsTrigger value="completeness">
                                <div className="relative">
                                    <FileText />
                                    {!report.completeness_result.is_complete && (
                                        <span className="bg-muted/500 absolute -top-0.5 -right-0.5 h-1.5 w-1.5 rounded-full sm:-top-1 sm:-right-1 sm:h-2 sm:w-2" />
                                    )}
                                </div>
                                <span className="hidden sm:inline">Completeness</span>
                            </TabsTrigger>
                            <TabsTrigger value="crossref">
                                <div className="relative">
                                    <Link2 />
                                    {!report.summary.cross_references_consistent && (
                                        <span className="bg-destructive/100 absolute -top-0.5 -right-0.5 h-1.5 w-1.5 rounded-full sm:-top-1 sm:-right-1 sm:h-2 sm:w-2" />
                                    )}
                                </div>
                                <span className="hidden sm:inline">Cross-Ref</span>
                            </TabsTrigger>
                            <TabsTrigger value="compliance">
                                <div className="relative">
                                    <Scale />
                                    {!report.summary.ra_12009_compliant && (
                                        <span className="bg-muted/500 absolute -top-0.5 -right-0.5 h-1.5 w-1.5 rounded-full sm:-top-1 sm:-right-1 sm:h-2 sm:w-2" />
                                    )}
                                </div>
                                <span className="hidden sm:inline">Compliance</span>
                            </TabsTrigger>
                        </TabsList>

                        <TabsContent value="integrity" className="mt-4">
                            {integrityResults.length === 0 ? (
                                <Card className="border-dashed">
                                    <CardContent className="py-12">
                                        <div className="flex flex-col items-center justify-center text-center">
                                            <div className="bg-muted mb-4 rounded-full p-3">
                                                <FileWarning className="text-muted-foreground h-6 w-6" />
                                            </div>
                                            <h3 className="mb-1 font-semibold">No Documents to Verify</h3>
                                            <p className="text-muted-foreground max-w-sm text-sm">
                                                There are no documents uploaded for this procurement stage yet. Upload
                                                documents to enable integrity verification.
                                            </p>
                                        </div>
                                    </CardContent>
                                </Card>
                            ) : (
                                <div className="flex flex-col gap-4">
                                    <div className="flex items-center gap-4 text-sm">
                                        <div className="flex items-center gap-1.5">
                                            <CheckCircle />
                                            <span className="font-medium">{validIntegrityCount} verified</span>
                                        </div>
                                        {invalidIntegrityCount > 0 && (
                                            <div className="flex items-center gap-1.5">
                                                <XCircle />
                                                <span className="text-destructive font-medium">
                                                    {invalidIntegrityCount} failed
                                                </span>
                                            </div>
                                        )}
                                    </div>
                                    <div className="grid gap-4 sm:grid-cols-2">
                                        {integrityResults.map((result, index) => {
                                            const isValid = result.is_valid && result.hash_match;

                                            return (
                                                <Card
                                                    key={index}
                                                    className={cn(
                                                        'transition-all',
                                                        isValid
                                                            ? 'border-green-200 dark:border-green-800'
                                                            : 'border-red-200 dark:border-red-800',
                                                    )}
                                                >
                                                    <CardHeader className="pb-2">
                                                        <div className="flex items-center justify-between">
                                                            <div className="flex items-center gap-2">
                                                                {isValid ? <CheckCircle /> : <XCircle />}
                                                                <CardTitle className="text-base">Document</CardTitle>
                                                            </div>
                                                            <Badge variant={isValid ? 'default' : 'destructive'}>
                                                                {isValid ? 'Verified' : 'Failed'}
                                                            </Badge>
                                                        </div>
                                                        <CardDescription
                                                            className="truncate text-xs"
                                                            title={result.file_key}
                                                        >
                                                            {result.file_key}
                                                        </CardDescription>
                                                    </CardHeader>

                                                    <CardContent className="pt-0">
                                                        <div className="flex flex-col gap-3">
                                                            {/* Hash Information */}
                                                            <div className="bg-muted/50 flex flex-col gap-2 rounded-lg p-2 sm:p-3">
                                                                <div className="flex items-center gap-2 text-xs sm:text-sm">
                                                                    <Hash className="text-muted-foreground h-3.5 w-3.5 sm:h-4 sm:w-4" />
                                                                    <span className="font-medium">
                                                                        Hash Verification
                                                                    </span>
                                                                </div>

                                                                <div className="grid grid-cols-1 gap-2 text-[10px] sm:grid-cols-2 sm:text-xs">
                                                                    <div className="flex flex-col gap-0.5">
                                                                        <span className="text-muted-foreground">
                                                                            Expected:
                                                                        </span>
                                                                        <TooltipProvider>
                                                                            <Tooltip>
                                                                                <TooltipTrigger
                                                                                    render={
                                                                                        <code className="bg-background block max-w-full cursor-help truncate rounded px-1.5 py-1 font-mono">
                                                                                            {shortenHash(
                                                                                                result.expected_hash,
                                                                                                6,
                                                                                            )}
                                                                                        </code>
                                                                                    }
                                                                                />
                                                                                <TooltipContent
                                                                                    side="bottom"
                                                                                    className="max-w-[280px] break-all"
                                                                                >
                                                                                    <p className="font-mono text-[10px] sm:text-xs">
                                                                                        {result.expected_hash || 'N/A'}
                                                                                    </p>
                                                                                </TooltipContent>
                                                                            </Tooltip>
                                                                        </TooltipProvider>
                                                                    </div>
                                                                    <div className="flex flex-col gap-0.5">
                                                                        <span className="text-muted-foreground">
                                                                            Actual:
                                                                        </span>
                                                                        <TooltipProvider>
                                                                            <Tooltip>
                                                                                <TooltipTrigger
                                                                                    render={
                                                                                        <code className="bg-background block max-w-full cursor-help truncate rounded px-1.5 py-1 font-mono">
                                                                                            {shortenHash(
                                                                                                result.actual_hash,
                                                                                                6,
                                                                                            )}
                                                                                        </code>
                                                                                    }
                                                                                />
                                                                                <TooltipContent
                                                                                    side="bottom"
                                                                                    className="max-w-[280px] break-all"
                                                                                >
                                                                                    <p className="font-mono text-[10px] sm:text-xs">
                                                                                        {result.actual_hash || 'N/A'}
                                                                                    </p>
                                                                                </TooltipContent>
                                                                            </Tooltip>
                                                                        </TooltipProvider>
                                                                    </div>
                                                                </div>

                                                                <div className="flex items-center gap-1 text-xs">
                                                                    {result.hash_match ? (
                                                                        <>
                                                                            <FileCheck className="text-primary h-3 w-3" />
                                                                            <span className="text-primary dark:text-primary">
                                                                                Hashes match
                                                                            </span>
                                                                        </>
                                                                    ) : (
                                                                        <>
                                                                            <AlertTriangle className="text-destructive h-3 w-3" />
                                                                            <span className="text-destructive dark:text-destructive">
                                                                                Hash mismatch detected
                                                                            </span>
                                                                        </>
                                                                    )}
                                                                </div>
                                                            </div>

                                                            {/* Errors */}
                                                            {result.errors.length > 0 && (
                                                                <div className="flex flex-col gap-1">
                                                                    {result.errors.map((error, index) => (
                                                                        <div
                                                                            key={index}
                                                                            className="text-destructive dark:text-destructive flex items-start gap-2 text-xs"
                                                                        >
                                                                            <XCircle className="mt-0.5 h-3 w-3 shrink-0" />
                                                                            <span>{error}</span>
                                                                        </div>
                                                                    ))}
                                                                </div>
                                                            )}

                                                            {/* Warnings */}
                                                            {result.warnings.length > 0 && (
                                                                <div className="flex flex-col gap-1">
                                                                    {result.warnings.map((warning, index) => (
                                                                        <div
                                                                            key={index}
                                                                            className="text-muted-foreground dark:text-muted-foreground flex items-start gap-2 text-xs"
                                                                        >
                                                                            <AlertTriangle className="mt-0.5 h-3 w-3 shrink-0" />
                                                                            <span>{warning}</span>
                                                                        </div>
                                                                    ))}
                                                                </div>
                                                            )}
                                                        </div>
                                                    </CardContent>
                                                </Card>
                                            );
                                        })}
                                    </div>
                                </div>
                            )}
                        </TabsContent>

                        <TabsContent value="completeness" className="mt-4">
                            <Card>
                                <CardHeader className="pb-3 sm:pb-4">
                                    <div className="flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
                                        <div className="flex flex-col gap-1">
                                            <CardTitle className="flex items-center gap-2 text-base sm:text-lg">
                                                <FileText />
                                                Document Completeness
                                            </CardTitle>
                                            <CardDescription className="text-xs sm:text-sm">
                                                Stage: {completeness.stage_display_name}
                                            </CardDescription>
                                        </div>
                                        <div className="flex flex-wrap items-center gap-2">
                                            <div className="bg-muted/50 flex items-center gap-1.5 rounded-md border px-2 py-1 sm:px-2.5 sm:py-1.5">
                                                <span className="text-muted-foreground text-xs">Required:</span>
                                                <span className="text-xs font-semibold tabular-nums sm:text-sm">
                                                    {completeness.document_counts.required}
                                                </span>
                                            </div>
                                            <div className="bg-primary/10 dark:bg-primary/10/50 flex items-center gap-1.5 rounded-md border border-green-200 px-2 py-1 sm:px-2.5 sm:py-1.5 dark:border-green-800">
                                                <span className="text-primary/70 dark:text-primary/70 text-xs">
                                                    Uploaded:
                                                </span>
                                                <span className="text-primary dark:text-primary text-xs font-semibold tabular-nums sm:text-sm">
                                                    {completeness.document_counts.uploaded}
                                                </span>
                                            </div>
                                            {completeness.document_counts.uploaded_optional > 0 && (
                                                <div className="bg-primary/10 dark:bg-primary/10/50 flex items-center gap-1.5 rounded-md border border-blue-200 px-2 py-1 sm:px-2.5 sm:py-1.5 dark:border-blue-800">
                                                    <span className="text-primary/70 dark:text-primary/70 text-xs">
                                                        Optional:
                                                    </span>
                                                    <span className="text-primary dark:text-primary text-xs font-semibold tabular-nums sm:text-sm">
                                                        {completeness.document_counts.uploaded_optional}
                                                    </span>
                                                </div>
                                            )}
                                            {completeness.document_counts.missing > 0 && (
                                                <div className="bg-destructive/10 dark:bg-destructive/10/50 flex items-center gap-1.5 rounded-md border border-red-200 px-2 py-1 sm:px-2.5 sm:py-1.5 dark:border-red-800">
                                                    <span className="text-destructive/70 dark:text-destructive/70 text-xs">
                                                        Missing:
                                                    </span>
                                                    <span className="text-destructive dark:text-destructive text-xs font-semibold tabular-nums sm:text-sm">
                                                        {completeness.document_counts.missing}
                                                    </span>
                                                </div>
                                            )}
                                            <Badge
                                                variant={completeness.is_complete ? 'default' : 'destructive'}
                                                className="text-[10px] sm:text-xs"
                                            >
                                                {completeness.is_complete ? (
                                                    <>
                                                        <CheckCircle className="mr-1 h-3 w-3" /> Complete
                                                    </>
                                                ) : (
                                                    <>
                                                        <AlertTriangle className="mr-1 h-3 w-3" /> Incomplete
                                                    </>
                                                )}
                                            </Badge>
                                        </div>
                                    </div>
                                    <div className="mt-3 flex flex-col gap-1.5 sm:mt-4">
                                        <div className="flex items-center justify-between text-xs sm:text-sm">
                                            <span className="text-muted-foreground">Progress</span>
                                            <span
                                                className={cn(
                                                    'font-bold tabular-nums',
                                                    completeness.completion_percentage === 100
                                                        ? 'text-primary'
                                                        : 'text-foreground',
                                                )}
                                            >
                                                {completeness.completion_percentage.toFixed(0)}%
                                            </span>
                                        </div>
                                        <div className="bg-muted h-2 overflow-hidden rounded-full sm:h-2.5">
                                            <div
                                                className={cn(
                                                    'h-full rounded-full transition-all duration-500',
                                                    progressColor,
                                                )}
                                                style={{ width: `${completeness.completion_percentage}%` }}
                                                role="progressbar"
                                                aria-valuenow={completeness.completion_percentage}
                                                aria-valuemin={0}
                                                aria-valuemax={100}
                                            />
                                        </div>
                                    </div>
                                </CardHeader>
                                <CardContent className="flex flex-col gap-4 gap-6 pt-0 sm:flex">
                                    {completeness.is_complete && completeness.missing_documents.length === 0 && (
                                        <div className="bg-primary/10/50 dark:bg-primary/10/20 flex items-center gap-3 rounded-lg border border-green-200 p-3 sm:p-4 dark:border-green-800">
                                            <div className="bg-primary/20 dark:bg-primary/20 shrink-0 rounded-full p-2">
                                                <CheckCircle />
                                            </div>
                                            <div className="min-w-0 flex-1">
                                                <p className="text-primary dark:text-primary text-sm font-medium">
                                                    All Documents Uploaded
                                                </p>
                                                <p className="text-primary/80 dark:text-primary/80 text-xs">
                                                    All {completeness.document_counts.required} required documents for
                                                    this stage have been successfully uploaded.
                                                </p>
                                            </div>
                                        </div>
                                    )}

                                    {completeness.missing_documents.length > 0 && (
                                        <div className="flex flex-col gap-3">
                                            <div className="flex items-center justify-between">
                                                <h4 className="flex items-center gap-2 text-sm font-semibold">
                                                    <XCircle />
                                                    Missing Documents
                                                </h4>
                                                <Badge variant="outline" className="text-xs">
                                                    {completeness.missing_documents.length} remaining
                                                </Badge>
                                            </div>
                                            <div className="divide-y divide-red-100 overflow-hidden rounded-lg border border-red-200 dark:divide-red-900 dark:border-red-800">
                                                {completeness.missing_documents.map((doc, index) => (
                                                    <div
                                                        key={index}
                                                        className="bg-destructive/10/50 hover:bg-destructive/10 dark:bg-destructive/10/20 dark:hover:bg-destructive/10/30 flex items-center gap-3 px-4 py-3 transition-colors"
                                                    >
                                                        <FileWarning />
                                                        <span className="text-sm">{doc}</span>
                                                    </div>
                                                ))}
                                            </div>
                                        </div>
                                    )}

                                    {completeness.uploaded_documents.length > 0 && (
                                        <details className="group">
                                            <summary className="flex cursor-pointer list-none items-center justify-between">
                                                <h4 className="flex items-center gap-2 text-sm font-semibold">
                                                    <CheckCircle />
                                                    Uploaded Documents
                                                </h4>
                                                <Badge variant="secondary" className="text-xs group-open:hidden">
                                                    {completeness.uploaded_documents.length} files
                                                </Badge>
                                            </summary>
                                            <div className="mt-3 divide-y overflow-hidden rounded-lg border">
                                                {completeness.uploaded_documents.map((doc, index) => (
                                                    <div
                                                        key={index}
                                                        className="hover:bg-muted/50 flex items-center gap-3 px-4 py-2.5 transition-colors"
                                                    >
                                                        <FileCheck />
                                                        <span className="text-sm">{doc}</span>
                                                    </div>
                                                ))}
                                            </div>
                                        </details>
                                    )}

                                    {completeness.warnings.length > 0 && (
                                        <div className="flex flex-col gap-2 pt-2">
                                            <h4 className="flex items-center gap-2 text-sm font-semibold">
                                                <AlertTriangle />
                                                Warnings
                                            </h4>
                                            <div className="flex flex-col gap-2">
                                                {completeness.warnings.map((warning, index) => (
                                                    <div
                                                        key={index}
                                                        className="bg-muted/50 dark:bg-muted/50/30 flex items-start gap-3 rounded-lg border border-yellow-200 p-3 text-sm dark:border-yellow-800"
                                                    >
                                                        <Info />
                                                        <span className="text-muted-foreground dark:text-muted-foreground">
                                                            {warning}
                                                        </span>
                                                    </div>
                                                ))}
                                            </div>
                                        </div>
                                    )}
                                </CardContent>
                            </Card>
                        </TabsContent>

                        <TabsContent value="crossref" className="mt-4">
                            <Card>
                                <CardHeader className="pb-4">
                                    <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                                        <div className="flex flex-col gap-1">
                                            <CardTitle className="flex items-center gap-2 text-lg">
                                                <Link2 />
                                                Cross-Reference Validation
                                            </CardTitle>
                                            <CardDescription>
                                                Expected PR Number:{' '}
                                                <code className="bg-muted text-foreground rounded px-1.5 py-0.5 font-mono">
                                                    {crossReference.pr_number}
                                                </code>
                                            </CardDescription>
                                        </div>
                                        <Badge
                                            variant={crossReference.is_consistent ? 'default' : 'destructive'}
                                            className="w-fit"
                                        >
                                            {crossReference.is_consistent ? (
                                                <>
                                                    <CheckCircle className="mr-1 h-3 w-3" /> Consistent
                                                </>
                                            ) : (
                                                <>
                                                    <XCircle className="mr-1 h-3 w-3" /> Inconsistent
                                                </>
                                            )}
                                        </Badge>
                                    </div>
                                </CardHeader>
                                <CardContent className="flex flex-col gap-6">
                                    {hasChecks && (
                                        <div className="flex items-center gap-4 border-b pb-2 text-sm">
                                            <div className="flex items-center gap-1.5">
                                                <CheckCircle />
                                                <span className="font-medium">{matchCount} matched</span>
                                            </div>
                                            {mismatchCount > 0 && (
                                                <div className="flex items-center gap-1.5">
                                                    <XCircle />
                                                    <span className="text-destructive font-medium">
                                                        {mismatchCount} mismatched
                                                    </span>
                                                </div>
                                            )}
                                        </div>
                                    )}

                                    {hasChecks ? (
                                        <div className="flex flex-col gap-3">
                                            <h4 className="text-sm font-semibold">PR Number Verification</h4>
                                            <div className="divide-y overflow-hidden rounded-lg border">
                                                {crossReference.pr_number_checks.map((check, index) => (
                                                    <div
                                                        key={index}
                                                        className={cn(
                                                            'flex flex-col gap-2 px-3 py-2.5 transition-colors sm:flex-row sm:items-center sm:justify-between sm:px-4 sm:py-3',
                                                            check.matches
                                                                ? 'bg-primary/10/50 hover:bg-primary/10 dark:bg-primary/10/20 dark:hover:bg-primary/10/30'
                                                                : 'bg-destructive/10/50 hover:bg-destructive/10 dark:bg-destructive/10/20 dark:hover:bg-destructive/10/30',
                                                        )}
                                                    >
                                                        <div className="flex min-w-0 items-center gap-2 sm:gap-3">
                                                            {check.matches ? <CheckCircle /> : <XCircle />}
                                                            <div className="min-w-0">
                                                                <p className="truncate text-xs font-medium sm:text-sm">
                                                                    {check.document_type_display}
                                                                </p>
                                                                <p className="text-muted-foreground truncate text-[10px] sm:text-xs">
                                                                    {check.file_key}
                                                                </p>
                                                            </div>
                                                        </div>
                                                        <div className="ml-6 shrink-0 sm:ml-4 sm:text-right">
                                                            <code
                                                                className={cn(
                                                                    'rounded px-1.5 py-0.5 font-mono text-[10px] sm:px-2 sm:py-1 sm:text-xs',
                                                                    check.matches
                                                                        ? 'bg-primary/20 text-primary dark:bg-primary/20 dark:text-primary'
                                                                        : 'bg-destructive/20 text-destructive dark:bg-destructive/20 dark:text-destructive',
                                                                )}
                                                            >
                                                                {check.pr_number_in_doc}
                                                            </code>
                                                            {!check.matches && (
                                                                <p className="text-destructive mt-0.5 text-[10px] sm:mt-1 sm:text-xs">
                                                                    Expected: {check.expected_pr_number}
                                                                </p>
                                                            )}
                                                        </div>
                                                    </div>
                                                ))}
                                            </div>
                                        </div>
                                    ) : (
                                        <div className="text-muted-foreground py-8 text-center">
                                            <Link2 className="mx-auto mb-2 h-8 w-8 opacity-50" />
                                            <p>No cross-reference checks available</p>
                                        </div>
                                    )}

                                    {crossReference.errors.length > 0 && (
                                        <div className="flex flex-col gap-3">
                                            <h4 className="flex items-center gap-2 text-sm font-semibold">
                                                <XCircle />
                                                Issues Found
                                            </h4>
                                            <div className="flex flex-col gap-2">
                                                {crossReference.errors.map((error, index) => (
                                                    <div
                                                        key={index}
                                                        className="bg-destructive/10 dark:bg-destructive/10/30 flex items-start gap-3 rounded-lg border border-red-200 p-3 text-sm dark:border-red-800"
                                                    >
                                                        <AlertTriangle />
                                                        <span className="text-destructive dark:text-destructive">
                                                            {error}
                                                        </span>
                                                    </div>
                                                ))}
                                            </div>
                                        </div>
                                    )}

                                    {crossReference.warnings.length > 0 && (
                                        <div className="flex flex-col gap-3">
                                            <h4 className="flex items-center gap-2 text-sm font-semibold">
                                                <AlertTriangle />
                                                Warnings
                                            </h4>
                                            <div className="flex flex-col gap-2">
                                                {crossReference.warnings.map((warning, index) => (
                                                    <div
                                                        key={index}
                                                        className="bg-muted/50 dark:bg-muted/50/30 flex items-start gap-3 rounded-lg border border-yellow-200 p-3 text-sm dark:border-yellow-800"
                                                    >
                                                        <Info />
                                                        <span className="text-muted-foreground dark:text-muted-foreground">
                                                            {warning}
                                                        </span>
                                                    </div>
                                                ))}
                                            </div>
                                        </div>
                                    )}
                                </CardContent>
                            </Card>
                        </TabsContent>

                        <TabsContent value="compliance" className="mt-4">
                            <Card>
                                <CardHeader className="pb-4">
                                    <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                                        <div className="flex flex-col gap-1">
                                            <CardTitle className="flex items-center gap-2 text-lg">
                                                <Scale />
                                                RA 12009 (NGPA) Compliance
                                            </CardTitle>
                                            <CardDescription>Stage: {compliance.stage_display_name}</CardDescription>
                                        </div>
                                        <Badge
                                            variant={compliance.is_compliant ? 'default' : 'destructive'}
                                            className="w-fit"
                                        >
                                            {compliance.is_compliant ? (
                                                <>
                                                    <CheckCircle className="mr-1 h-3 w-3" /> Compliant
                                                </>
                                            ) : (
                                                <>
                                                    <XCircle className="mr-1 h-3 w-3" /> Non-Compliant
                                                </>
                                            )}
                                        </Badge>
                                    </div>
                                </CardHeader>
                                <CardContent className="flex flex-col gap-6">
                                    {compliance.document_type_checks.length > 0 && (
                                        <div className="flex items-center gap-4 border-b pb-2 text-sm">
                                            <div className="flex items-center gap-1.5">
                                                <CheckCircle />
                                                <span className="font-medium">{validComplianceCount} valid</span>
                                            </div>
                                            <div className="text-muted-foreground flex items-center gap-1.5">
                                                <FileText />
                                                <span>
                                                    {requiredDocs.length} required, {optionalDocs.length} optional
                                                </span>
                                            </div>
                                        </div>
                                    )}

                                    {requiredDocs.length > 0 && (
                                        <div className="flex flex-col gap-3">
                                            <h4 className="flex flex-wrap items-center gap-2 text-sm font-semibold">
                                                Required Documents
                                                <Badge variant="outline" className="text-[10px] font-normal sm:text-xs">
                                                    {requiredDocs.filter((c) => c.valid).length}/{requiredDocs.length}{' '}
                                                    valid
                                                </Badge>
                                            </h4>
                                            <div className="divide-y overflow-hidden rounded-lg border">
                                                {requiredDocs.map((check, index) => (
                                                    <div
                                                        key={index}
                                                        className={cn(
                                                            'flex flex-col gap-2 px-3 py-2.5 transition-colors sm:flex-row sm:items-center sm:justify-between sm:px-4 sm:py-3',
                                                            check.valid
                                                                ? 'bg-primary/10/50 hover:bg-primary/10 dark:bg-primary/10/20 dark:hover:bg-primary/10/30'
                                                                : 'bg-muted/50/50 hover:bg-muted/50 dark:bg-muted/50/20 dark:hover:bg-muted/50/30',
                                                        )}
                                                    >
                                                        <div className="flex min-w-0 items-center gap-2 sm:gap-3">
                                                            {check.valid ? <CheckCircle /> : <AlertTriangle />}
                                                            <div className="min-w-0">
                                                                <p className="truncate text-xs font-medium sm:text-sm">
                                                                    {check.document_type_display}
                                                                </p>
                                                                <p className="text-muted-foreground truncate text-[10px] sm:text-xs">
                                                                    {check.file_key}
                                                                </p>
                                                            </div>
                                                        </div>
                                                        <Badge
                                                            variant={check.valid ? 'default' : 'outline'}
                                                            className={cn(
                                                                'ml-6 w-fit shrink-0 text-[10px] sm:ml-0 sm:text-xs',
                                                                !check.valid &&
                                                                    'text-muted-foreground dark:text-muted-foreground border-amber-300 dark:border-amber-700',
                                                            )}
                                                        >
                                                            {check.valid ? 'Valid' : 'Review'}
                                                        </Badge>
                                                    </div>
                                                ))}
                                            </div>
                                        </div>
                                    )}

                                    {optionalDocs.length > 0 && (
                                        <details className="group">
                                            <summary className="flex cursor-pointer list-none items-center justify-between">
                                                <h4 className="flex items-center gap-2 text-sm font-semibold">
                                                    Optional Documents
                                                </h4>
                                                <Badge variant="secondary" className="text-xs group-open:hidden">
                                                    {optionalDocs.length} documents
                                                </Badge>
                                            </summary>
                                            <div className="mt-3 divide-y overflow-hidden rounded-lg border">
                                                {optionalDocs.map((check, index) => (
                                                    <div
                                                        key={index}
                                                        className="hover:bg-muted/50 flex items-center justify-between px-4 py-2.5 transition-colors"
                                                    >
                                                        <div className="flex min-w-0 items-center gap-3">
                                                            {check.valid ? <CheckCircle /> : <AlertTriangle />}
                                                            <span className="truncate text-sm">
                                                                {check.document_type_display}
                                                            </span>
                                                        </div>
                                                        <Badge variant="secondary" className="shrink-0 text-xs">
                                                            Optional
                                                        </Badge>
                                                    </div>
                                                ))}
                                            </div>
                                        </details>
                                    )}

                                    {compliance.document_type_checks.length === 0 && (
                                        <div className="text-muted-foreground py-8 text-center">
                                            <Scale className="mx-auto mb-2 h-8 w-8 opacity-50" />
                                            <p>No compliance checks available for this stage</p>
                                        </div>
                                    )}

                                    {compliance.errors.length > 0 && (
                                        <div className="flex flex-col gap-3">
                                            <h4 className="flex items-center gap-2 text-sm font-semibold">
                                                <XCircle />
                                                Compliance Violations
                                            </h4>
                                            <div className="flex flex-col gap-2">
                                                {compliance.errors.map((error, index) => (
                                                    <div
                                                        key={index}
                                                        className="bg-destructive/10 dark:bg-destructive/10/30 flex items-start gap-3 rounded-lg border border-red-200 p-3 text-sm dark:border-red-800"
                                                    >
                                                        <AlertTriangle />
                                                        <span className="text-destructive dark:text-destructive">
                                                            {error}
                                                        </span>
                                                    </div>
                                                ))}
                                            </div>
                                        </div>
                                    )}

                                    {compliance.warnings.length > 0 && (
                                        <div className="flex flex-col gap-3">
                                            <h4 className="flex items-center gap-2 text-sm font-semibold">
                                                <AlertTriangle />
                                                Compliance Warnings
                                            </h4>
                                            <div className="flex flex-col gap-2">
                                                {compliance.warnings.map((warning, index) => (
                                                    <div
                                                        key={index}
                                                        className="bg-muted/50 dark:bg-muted/50/30 flex items-start gap-3 rounded-lg border border-yellow-200 p-3 text-sm dark:border-yellow-800"
                                                    >
                                                        <Info />
                                                        <span className="text-muted-foreground dark:text-muted-foreground">
                                                            {warning}
                                                        </span>
                                                    </div>
                                                ))}
                                            </div>
                                        </div>
                                    )}
                                </CardContent>
                            </Card>
                        </TabsContent>
                    </Tabs>

                    {/* Footer */}
                    <Card className="bg-muted/30 print:bg-transparent">
                        <CardContent className="p-3 sm:px-6 sm:py-4">
                            <div className="text-muted-foreground flex flex-col gap-1.5 text-xs sm:flex-row sm:items-center sm:justify-between sm:gap-2 sm:text-sm">
                                <div className="flex items-center gap-1.5 sm:gap-2">
                                    <Info className="h-3.5 w-3.5 shrink-0 sm:h-4 sm:w-4" />
                                    <span className="leading-tight">
                                        Report generated on {format(new Date(report.generated_at), 'MMM d, yyyy')} at{' '}
                                        {format(new Date(report.generated_at), 'h:mm a')}
                                    </span>
                                </div>
                                {report.verified_by && (
                                    <span className="ml-5 sm:ml-0">Verified by User #{report.verified_by}</span>
                                )}
                            </div>
                        </CardContent>
                    </Card>
                </div>
            </div>
        </AppLayout>
    );
}
