import FileUploadArea from '@/components/file-upload-area';
import { HeroCard } from '@/components/hero-card';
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
import { Calendar } from '@/components/ui/calendar';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Progress } from '@/components/ui/progress';
import { Spinner } from '@/components/ui/spinner';
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from '@/components/ui/tooltip';
import { useBlockchainJob } from '@/hooks/use-blockchain-job';
import { useStageActions } from '@/hooks/use-stage-actions';
import AppLayout from '@/layouts/app-layout';
import {
    getNextStageLink,
    getStageCompletionPercentage,
    getUploadedOptionalCount,
    getUploadedRequiredCount,
    hasUploadedAllRequiredDocuments,
} from '@/lib/stage-upload';
import type { SharedData, WorkflowInfo } from '@/types';
import type { DocumentGuide, UploadedDocument } from '@/types/document-guide';
import {
    getDashboardBreadcrumb,
    getProcurementDetailBreadcrumb,
    getProcurementsListBreadcrumb,
} from '@/utils/breadcrumbs';
import { Head, Link, router, usePage } from '@inertiajs/react';
import { format, parseISO } from 'date-fns';
import {
    AlertCircle,
    ArrowRight,
    CalendarIcon,
    CheckCircle2,
    Clock,
    FileCheck2,
    FileText,
    LoaderCircle,
    Lock,
    MapPin,
    RotateCcw,
} from 'lucide-react';
import { useCallback, useMemo, useState } from 'react';
import { toast } from '@/components/ui/toast';

interface ConfirmDialogState {
    open: boolean;
    documentValue: string;
    documentName: string;
}

interface StageUploadProps {
    procurement: {
        pr_number: string;
        title: string;
        status?: string;
        stage_value?: string;
        current_stage?: string | null;
        delivery_location?: string | null;
        delivery_date?: string | null;
        delivery_term_days?: number | null;
        blockchain_write_status: string;
    };
    workflowInfo?: WorkflowInfo;
    documentGuide?: DocumentGuide;
    uploadedDocuments?: UploadedDocument[];
}

export default function StageUpload({
    procurement,
    workflowInfo,
    documentGuide,
    uploadedDocuments = [],
}: StageUploadProps) {
    const [files, setFiles] = useState<Record<string, File | null>>({});
    const [dragging, setDragging] = useState<Record<string, boolean>>({});
    const [isUploading, setIsUploading] = useState(false);
    const [isMarkingComplete, setIsMarkingComplete] = useState(false);
    const [isSavingDelivery, setIsSavingDelivery] = useState(false);
    const [stageError, setStageError] = useState('');
    const [confirmDialog, setConfirmDialog] = useState<ConfirmDialogState>({
        open: false,
        documentValue: '',
        documentName: '',
    });
    const [completeDialog, setCompleteDialog] = useState(false);

    const [deliveryForm, setDeliveryForm] = useState({
        delivery_location: procurement.delivery_location ?? '',
        delivery_date: procurement.delivery_date ?? '',
        delivery_term_days: procurement.delivery_term_days?.toString() ?? '',
    });
    const [deliveryDetailsSaved, setDeliveryDetailsSaved] = useState(
        Boolean(procurement.delivery_location && procurement.delivery_date && procurement.delivery_term_days),
    );

    const { submitAndPoll } = useBlockchainJob();
    const { auth } = usePage<SharedData>().props;
    const role = auth.role ?? auth.user?.role ?? undefined;

    const stageValue = procurement.stage_value ?? '';
    const stageStatus = useMemo(() => {
        const stageData = workflowInfo?.workflow.stages.find((stage) => stage.value === stageValue);
        const isCurrent = procurement.current_stage === stageValue;
        const isCompleted = stageData?.is_completed ?? false;
        return { isCompleted, isCurrent, isFuture: !isCurrent && !isCompleted };
    }, [procurement.current_stage, stageValue, workflowInfo]);
    const { isCompleted: isStageCompleted, isFuture: isStageFuture } = stageStatus;
    const deliveryDate = deliveryForm.delivery_date ? parseISO(deliveryForm.delivery_date) : undefined;
    const deliveryDateDisabled = isStageCompleted || deliveryDetailsSaved || isStageFuture;
    const nextStage = getNextStageLink(stageValue, workflowInfo?.workflow.stages);

    const actions = useStageActions(stageValue, documentGuide?.phase_key);

    const breadcrumbs = [
        getDashboardBreadcrumb(role),
        getProcurementsListBreadcrumb(role),
        { ...getProcurementDetailBreadcrumb(role, procurement.pr_number), title: procurement.title },
        { title: documentGuide?.stage_display_name ?? 'Upload', href: '#' },
    ];

    const publishedDocumentTypes = useMemo(
        () =>
            uploadedDocuments
                .filter((document) => document.blockchain_write_status === 'done')
                .map((document) => document.document_type),
        [uploadedDocuments],
    );

    const documentOptions = [
        ...(documentGuide?.required_documents ?? []),
        ...(documentGuide?.optional_documents ?? []),
    ];
    const uploadedRequiredCount = getUploadedRequiredCount(documentGuide, publishedDocumentTypes);
    const uploadedOptionalCount = getUploadedOptionalCount(documentGuide, publishedDocumentTypes);
    const completionPercentage = getStageCompletionPercentage(documentGuide, uploadedRequiredCount);
    const allRequiredUploaded = hasUploadedAllRequiredDocuments(documentGuide, uploadedRequiredCount);
    const isBusy = isUploading || isMarkingComplete || procurement.blockchain_write_status === 'pending';

    const handleMarkComplete = useCallback(async () => {
        setCompleteDialog(false);
        setIsMarkingComplete(true);
        setStageError('');
        const loadingToast = toast.add({ type: 'loading', title: 'Recording on blockchain...' });
        try {
            await submitAndPoll(
                actions.complete({ pr_number: procurement.pr_number, stage: stageValue }).url,
                new FormData(),
            );
            toast.add({ type: 'success', title: 'Stage marked as complete!', id: loadingToast });
            router.reload();
        } catch (error) {
            toast.add({
                type: 'error',
                title: 'Failed to mark stage as complete',
                id: loadingToast,
                description: error instanceof Error ? error.message : undefined,
            });
            setStageError(error instanceof Error ? error.message : 'Unable to complete this stage.');
        } finally {
            setIsMarkingComplete(false);
        }
    }, [actions, procurement.pr_number, stageValue, submitAndPoll]);

    const handleFileChange = (documentValue: string) => (event: React.ChangeEvent<HTMLInputElement>) => {
        const file = event.target.files?.[0];
        if (file) {
            setFiles((previous) => ({ ...previous, [documentValue]: file }));
        }
    };

    const handleUploadClick = (documentValue: string, documentName: string) => {
        if (!files[documentValue]) {
            toast.add({ type: 'error', title: 'No file selected' });
            return;
        }
        setConfirmDialog({ open: true, documentValue, documentName });
    };

    const handleConfirmUpload = useCallback(async () => {
        const file = files[confirmDialog.documentValue];
        if (!file) {
            return;
        }

        const uploadToast = toast.add({ type: 'loading', title: 'Uploading document...' });
        setIsUploading(true);
        setConfirmDialog((previous) => ({ ...previous, open: false }));

        const formData = new FormData();
        formData.append('document_file', file);
        formData.append('document_type', confirmDialog.documentValue);
        formData.append('description', confirmDialog.documentName);

        try {
            await submitAndPoll(actions.upload({ pr_number: procurement.pr_number, stage: stageValue }).url, formData);
            toast.add({ type: 'success', title: 'Document uploaded successfully!', id: uploadToast });
            setFiles((previous) => ({ ...previous, [confirmDialog.documentValue]: null }));
            router.reload({ only: ['uploadedDocuments', 'procurement', 'workflowInfo'] });
        } catch (error) {
            toast.add({
                type: 'error',
                title: 'Upload failed',
                id: uploadToast,
                description: error instanceof Error ? error.message : 'Error',
            });
        } finally {
            setIsUploading(false);
        }
    }, [
        actions,
        confirmDialog.documentValue,
        confirmDialog.documentName,
        files,
        procurement.pr_number,
        stageValue,
        submitAndPoll,
    ]);

    const handleSaveDeliveryDetails = useCallback(async () => {
        setIsSavingDelivery(true);
        setStageError('');
        try {
            const formData = new FormData();
            formData.append('delivery_location', deliveryForm.delivery_location);
            formData.append('delivery_date', deliveryForm.delivery_date);
            formData.append('delivery_term_days', deliveryForm.delivery_term_days);
            await submitAndPoll(actions.deliveryDetails({ pr_number: procurement.pr_number }).url, formData);
            toast.add({ type: 'success', title: 'Delivery details saved' });
            setDeliveryDetailsSaved(true);
            router.reload({ only: ['procurement'] });
        } catch (error) {
            toast.add({
                type: 'error',
                title: 'Failed to save delivery details',
                description: error instanceof Error ? error.message : undefined,
            });
            setStageError(error instanceof Error ? error.message : 'Unable to save the delivery details.');
        } finally {
            setIsSavingDelivery(false);
        }
    }, [actions, deliveryForm, procurement.pr_number, submitAndPoll]);

    const handleDeliveryFormChange = useCallback((field: keyof typeof deliveryForm, value: string) => {
        setDeliveryForm((previous) => ({ ...previous, [field]: value }));
    }, []);

    const handleDragStateChange = useCallback((documentValue: string, isDocumentDragging: boolean) => {
        setDragging((previous) => ({ ...previous, [documentValue]: isDocumentDragging }));
    }, []);

    const handleFileDrop = useCallback((documentValue: string, file: File | null) => {
        if (!file) {
            return;
        }

        setFiles((previous) => ({ ...previous, [documentValue]: file }));
    }, []);

    const handleRemoveFile = useCallback((documentValue: string) => {
        setFiles((previous) => ({ ...previous, [documentValue]: null }));
    }, []);

    const skipStage = useCallback(async () => {
        setStageError('');
        const loadingToast = toast.add({ type: 'loading', title: 'Skipping stage...' });
        try {
            const formData = new FormData();
            formData.append('reason', 'Optional stage skipped.');
            await submitAndPoll(actions.skip({ pr_number: procurement.pr_number, stage: stageValue }).url, formData);
            toast.add({ type: 'success', title: 'Stage skipped', id: loadingToast });
            router.reload({ only: ['uploadedDocuments', 'procurement', 'workflowInfo'] });
        } catch (error) {
            toast.add({
                type: 'error',
                title: 'Failed to skip this stage',
                id: loadingToast,
                description: error instanceof Error ? error.message : undefined,
            });
            setStageError(error instanceof Error ? error.message : 'Unable to skip this stage.');
        }
    }, [actions, procurement.pr_number, stageValue, submitAndPoll]);

    const repeatStage = useCallback(async () => {
        setStageError('');
        const loadingToast = toast.add({ type: 'loading', title: 'Issuing another bulletin...' });
        try {
            const formData = new FormData();
            formData.append('reason', 'Additional bulletin required');
            await submitAndPoll(actions.repeat({ pr_number: procurement.pr_number, stage: stageValue }).url, formData);
            toast.add({ type: 'success', title: 'Another bulletin was issued', id: loadingToast });
            router.reload({ only: ['uploadedDocuments', 'procurement', 'workflowInfo'] });
        } catch (error) {
            toast.add({
                type: 'error',
                title: 'Failed to issue another bulletin',
                id: loadingToast,
                description: error instanceof Error ? error.message : undefined,
            });
            setStageError(error instanceof Error ? error.message : 'Unable to repeat this stage.');
        }
    }, [actions, procurement.pr_number, stageValue, submitAndPoll]);

    return (
        <AppLayout breadcrumbs={breadcrumbs}>
            <Head title={documentGuide?.stage_display_name ?? 'Procurement Stage'} />

            <div className="flex flex-1 flex-col gap-4 p-4 sm:gap-6 sm:p-6">
                <HeroCard
                    icon={FileCheck2}
                    title={documentGuide?.stage_display_name ?? 'Procurement Stage'}
                    description={
                        <div className="flex flex-col gap-1">
                            <span className="text-foreground line-clamp-2 font-semibold md:line-clamp-none">
                                {procurement.title}
                            </span>
                            <span>{procurement.pr_number} &bull; Upload and verify documents for this stage</span>
                        </div>
                    }
                    actions={
                        <div className="flex flex-wrap items-center gap-2">
                            <Badge variant="outline" className="font-mono text-[10px] sm:text-xs">
                                {procurement.pr_number}
                            </Badge>
                            {documentGuide?.mode_display_name && (
                                <Badge variant="secondary" className="text-[10px] sm:text-xs">
                                    {documentGuide.mode_display_name}
                                </Badge>
                            )}
                        </div>
                    }
                />

                <div className="grid grid-cols-1 gap-4 sm:gap-6 lg:grid-cols-3">
                    <Card className="border-sidebar-border/70 dark:border-sidebar-border h-fit shadow-md">
                        <CardHeader className="border-b pb-4">
                            <CardTitle className="text-muted-foreground flex items-center gap-2 text-xs font-semibold tracking-tight uppercase">
                                <Clock className="h-3.5 w-3.5" />
                                Workflow Progress
                            </CardTitle>
                        </CardHeader>
                        <CardContent className="flex flex-col gap-6 p-6">
                            {workflowInfo && (
                                <div className="flex flex-col gap-6">
                                    <div className="flex items-center justify-between gap-2">
                                        {workflowInfo.mode && (
                                            <TooltipProvider>
                                                <Tooltip>
                                                    <TooltipTrigger
                                                        render={
                                                            <Badge
                                                                variant="outline"
                                                                className="bg-primary/5 text-primary border-primary/20 cursor-help"
                                                            >
                                                                {workflowInfo.mode.display_name}
                                                            </Badge>
                                                        }
                                                    />
                                                    <TooltipContent side="bottom" className="max-w-sm">
                                                        <p className="text-sm">{workflowInfo.mode.description}</p>
                                                        <p className="text-muted-foreground mt-1 text-xs">
                                                            Reference: NGPA IRR {workflowInfo.mode.irr_section}
                                                        </p>
                                                    </TooltipContent>
                                                </Tooltip>
                                            </TooltipProvider>
                                        )}
                                    </div>

                                    <div className="flex flex-wrap gap-2.5">
                                        {workflowInfo.workflow.stages.map((stage, index) => (
                                            <TooltipProvider key={stage.value}>
                                                <Tooltip>
                                                    <TooltipTrigger
                                                        render={
                                                            <Link
                                                                href={stage.url || '#'}
                                                                className={`flex h-9 w-9 items-center justify-center rounded-full border-2 transition-all hover:scale-110 ${
                                                                    stage.value === procurement.stage_value
                                                                        ? 'bg-primary border-primary text-primary-foreground ring-primary/20 ring-4'
                                                                        : stage.is_completed
                                                                          ? 'bg-primary/100 border-green-500 text-white shadow-sm'
                                                                          : stage.is_optional
                                                                            ? 'border-muted-foreground/40 text-muted-foreground/40 border-dashed'
                                                                            : 'border-muted-foreground/20 text-muted-foreground/20 bg-muted/30'
                                                                }`}
                                                            >
                                                                {stage.is_completed ? (
                                                                    <CheckCircle2 />
                                                                ) : (
                                                                    <span className="text-xs font-bold">
                                                                        {index + 1}
                                                                    </span>
                                                                )}
                                                            </Link>
                                                        }
                                                    />
                                                    <TooltipContent side="right" className="flex flex-col gap-1">
                                                        <span className="font-bold">{stage.display_name}</span>
                                                        <span className="text-[10px] opacity-70">Step {index + 1}</span>
                                                    </TooltipContent>
                                                </Tooltip>
                                            </TooltipProvider>
                                        ))}
                                    </div>

                                    {documentGuide && (
                                        <div className="flex flex-col gap-3 border-t pt-4">
                                            <div className="flex items-center justify-between text-xs font-bold">
                                                <span className="text-muted-foreground tracking-wider uppercase">
                                                    Completion
                                                </span>
                                                <span className="text-primary">{completionPercentage}%</span>
                                            </div>
                                            <Progress value={completionPercentage} className="h-2 rounded-full" />
                                            <p className="text-muted-foreground text-[10px] italic">
                                                {uploadedRequiredCount} of {documentGuide.counts.required_count}{' '}
                                                required
                                                {documentGuide.counts.optional_count > 0 && (
                                                    <>
                                                        {' '}
                                                        &middot; {uploadedOptionalCount} of{' '}
                                                        {documentGuide.counts.optional_count} optional
                                                    </>
                                                )}
                                            </p>
                                        </div>
                                    )}

                                    <div className="flex flex-col gap-2 border-t pt-4 text-[10px]">
                                        <div className="flex items-center gap-2">
                                            <div className="bg-primary h-2 w-2 rounded-full" />{' '}
                                            <span>Current Stage</span>
                                        </div>
                                        <div className="flex items-center gap-2">
                                            <div className="bg-primary/100 h-2 w-2 rounded-full" />{' '}
                                            <span>Completed</span>
                                        </div>
                                        <div className="flex items-center gap-2">
                                            <div className="bg-muted/30 border-muted-foreground/20 h-2 w-2 rounded-full border" />
                                            <span>Pending</span>
                                        </div>
                                        <div className="flex items-center gap-2">
                                            <div className="border-muted-foreground/50 h-2 w-2 rounded-full border border-dashed" />
                                            <span>Optional</span>
                                        </div>
                                    </div>
                                </div>
                            )}

                            {procurement.stage_value === 'notice_to_proceed' && (
                                <div className="mt-4 flex flex-col gap-4 border-t pt-6">
                                    <h4 className="text-muted-foreground flex items-center gap-2 text-xs font-bold uppercase">
                                        <MapPin className="h-3.5 w-3.5" />
                                        Delivery Info
                                    </h4>
                                    <div className="flex flex-col gap-3">
                                        <div className="flex flex-col gap-1">
                                            <Label className="text-[10px] tracking-tighter uppercase opacity-70">
                                                Location
                                            </Label>
                                            <Input
                                                value={deliveryForm.delivery_location}
                                                onChange={(event) =>
                                                    handleDeliveryFormChange('delivery_location', event.target.value)
                                                }
                                                disabled={isStageCompleted || deliveryDetailsSaved || isStageFuture}
                                                className="bg-muted/30 h-8 text-xs"
                                            />
                                        </div>
                                        <Field data-disabled={deliveryDateDisabled || undefined}>
                                            <FieldLabel htmlFor="delivery_date">Delivery Date</FieldLabel>
                                            <Popover>
                                                <PopoverTrigger
                                                    render={
                                                        <Button
                                                            type="button"
                                                            id="delivery_date"
                                                            variant="outline"
                                                            className="justify-start font-normal"
                                                            disabled={deliveryDateDisabled}
                                                        />
                                                    }
                                                >
                                                    <CalendarIcon data-icon="inline-start" />
                                                    {deliveryDate ? format(deliveryDate, 'PPP') : 'Pick a date'}
                                                </PopoverTrigger>
                                                <PopoverContent className="w-auto p-0" align="start">
                                                    <Calendar
                                                        mode="single"
                                                        selected={deliveryDate}
                                                        defaultMonth={deliveryDate}
                                                        captionLayout="dropdown"
                                                        onSelect={(date) =>
                                                            handleDeliveryFormChange(
                                                                'delivery_date',
                                                                date ? format(date, 'yyyy-MM-dd') : '',
                                                            )
                                                        }
                                                    />
                                                </PopoverContent>
                                            </Popover>
                                        </Field>
                                        <div className="flex flex-col gap-1">
                                            <Label className="text-[10px] tracking-tighter uppercase opacity-70">
                                                Term (Days)
                                            </Label>
                                            <Input
                                                type="number"
                                                value={deliveryForm.delivery_term_days}
                                                onChange={(event) =>
                                                    handleDeliveryFormChange('delivery_term_days', event.target.value)
                                                }
                                                disabled={isStageCompleted || deliveryDetailsSaved || isStageFuture}
                                                className="bg-muted/30 h-8 text-xs"
                                            />
                                        </div>
                                        {!deliveryDetailsSaved && !isStageCompleted && !isStageFuture && (
                                            <Button
                                                onClick={handleSaveDeliveryDetails}
                                                disabled={isSavingDelivery}
                                                className="h-8 w-full text-xs"
                                            >
                                                {isSavingDelivery ? <Spinner /> : 'Save Details'}
                                            </Button>
                                        )}
                                    </div>
                                </div>
                            )}
                        </CardContent>
                    </Card>

                    <div className="flex flex-col gap-6 lg:col-span-2">
                        <Card className="border-sidebar-border/70 dark:border-sidebar-border min-h-[400px] shadow-md lg:col-span-2">
                            <CardContent className="flex flex-col gap-8 p-6">
                                {isStageFuture ? (
                                    <div className="text-muted-foreground flex flex-col items-center justify-center py-20 text-center opacity-30">
                                        <Lock size={48} className="mb-4" />
                                        <h3 className="text-foreground text-lg font-semibold">Stage is Locked</h3>
                                        <p className="mt-1 max-w-xs text-xs italic">
                                            Please finish the current stage tasks first.
                                        </p>
                                    </div>
                                ) : (
                                    <div className="flex flex-col gap-6">
                                        {documentGuide &&
                                            documentOptions.map((document) => {
                                                const isUploaded = publishedDocumentTypes.includes(document.value);
                                                const isRequired = documentGuide.required_documents.some(
                                                    (requiredDocument) => requiredDocument.value === document.value,
                                                );

                                                return (
                                                    <div
                                                        key={document.value}
                                                        className="bg-card/50 hover:bg-card relative rounded-2xl border p-5 transition-all hover:shadow-sm"
                                                    >
                                                        <div className="mb-4 flex items-start justify-between">
                                                            <div className="flex flex-col gap-1 text-left">
                                                                <div className="flex items-center gap-2">
                                                                    <h4 className="text-base font-semibold">
                                                                        {document.display_name}
                                                                    </h4>
                                                                    {isRequired && (
                                                                        <Badge
                                                                            variant="destructive"
                                                                            className="h-4 px-1 text-[9px] font-bold uppercase"
                                                                        >
                                                                            Required
                                                                        </Badge>
                                                                    )}
                                                                </div>
                                                                {document.description && (
                                                                    <p className="text-muted-foreground text-xs leading-relaxed">
                                                                        {document.description}
                                                                    </p>
                                                                )}
                                                            </div>
                                                            {isUploaded && (
                                                                <Badge className="bg-primary/100 hover:bg-primary py-0 text-[10px]">
                                                                    <CheckCircle2 className="mr-1 h-3 w-3" /> UPLOADED
                                                                </Badge>
                                                            )}
                                                        </div>

                                                        {!isUploaded && !isStageCompleted && (
                                                            <div className="flex flex-col items-stretch gap-4 lg:flex-row">
                                                                <div className="flex-1">
                                                                    <FileUploadArea
                                                                        label=""
                                                                        file={files[document.value] || null}
                                                                        isDragging={dragging[document.value] || false}
                                                                        onFileChange={handleFileChange(document.value)}
                                                                        onDragEnter={(event) => {
                                                                            event.preventDefault();
                                                                            handleDragStateChange(document.value, true);
                                                                        }}
                                                                        onDragLeave={(event) => {
                                                                            event.preventDefault();
                                                                            handleDragStateChange(
                                                                                document.value,
                                                                                false,
                                                                            );
                                                                        }}
                                                                        onDragOver={(event) => event.preventDefault()}
                                                                        onDrop={(event) => {
                                                                            event.preventDefault();
                                                                            handleDragStateChange(
                                                                                document.value,
                                                                                false,
                                                                            );
                                                                            handleFileDrop(
                                                                                document.value,
                                                                                event.dataTransfer.files[0] ?? null,
                                                                            );
                                                                        }}
                                                                        onRemove={() =>
                                                                            handleRemoveFile(document.value)
                                                                        }
                                                                        inputId={`file-${document.value}`}
                                                                    />
                                                                </div>
                                                                <Button
                                                                    onClick={() =>
                                                                        handleUploadClick(
                                                                            document.value,
                                                                            document.display_name,
                                                                        )
                                                                    }
                                                                    disabled={!files[document.value] || isUploading}
                                                                    className="shadow-sm transition-transform active:scale-95 lg:h-auto lg:w-[120px]"
                                                                >
                                                                    {isUploading ? <Spinner /> : 'UPLOAD'}
                                                                </Button>
                                                            </div>
                                                        )}
                                                    </div>
                                                );
                                            })}
                                    </div>
                                )}
                            </CardContent>
                        </Card>

                        <Card>
                            <CardHeader>
                                <CardTitle>Uploaded for this stage</CardTitle>
                                <CardDescription>
                                    Documents published to the blockchain for this procurement stage.
                                </CardDescription>
                            </CardHeader>
                            <CardContent className="space-y-3">
                                {uploadedDocuments.length === 0 ? (
                                    <p className="text-muted-foreground rounded-lg border border-dashed py-8 text-center text-sm">
                                        No documents uploaded yet.
                                    </p>
                                ) : (
                                    uploadedDocuments.map((document) => {
                                        const option = documentOptions.find(
                                            (item) => item.value === document.document_type,
                                        );
                                        return (
                                            <article
                                                key={document.id}
                                                className="flex flex-wrap items-center gap-3 rounded-lg border p-3"
                                            >
                                                <FileText className="text-muted-foreground size-5" />
                                                <div className="min-w-0 flex-1">
                                                    <p className="font-medium">
                                                        {option?.display_name ?? document.document_type}
                                                    </p>
                                                    <p className="text-muted-foreground truncate text-sm">
                                                        {document.filename}
                                                    </p>
                                                    {document.blockchain_write_error && (
                                                        <p className="text-destructive mt-1 text-sm">
                                                            {document.blockchain_write_error}
                                                        </p>
                                                    )}
                                                </div>
                                                <Badge
                                                    variant={
                                                        document.blockchain_write_status === 'done'
                                                            ? 'default'
                                                            : document.blockchain_write_status === 'failed'
                                                              ? 'destructive'
                                                              : 'outline'
                                                    }
                                                >
                                                    {document.blockchain_write_status === 'done' ? (
                                                        <CheckCircle2 />
                                                    ) : document.blockchain_write_status === 'pending' ? (
                                                        <LoaderCircle className="animate-spin" />
                                                    ) : (
                                                        <AlertCircle />
                                                    )}
                                                    {document.blockchain_write_status === 'done'
                                                        ? 'Published'
                                                        : document.blockchain_write_status === 'failed'
                                                          ? 'Failed'
                                                          : 'Publishing'}
                                                </Badge>
                                            </article>
                                        );
                                    })
                                )}
                            </CardContent>
                        </Card>

                        <CardFooter className="bg-muted/5 flex flex-col gap-4 rounded-b-xl border-t p-6">
                            {stageError && <p className="text-destructive text-sm">{stageError}</p>}
                            {documentGuide?.is_optional && (
                                <button
                                    type="button"
                                    disabled={isBusy}
                                    onClick={() => void skipStage()}
                                    className="text-muted-foreground hover:text-foreground text-xs font-semibold tracking-tight uppercase disabled:opacity-50"
                                >
                                    Skip optional stage
                                </button>
                            )}
                            {documentGuide?.is_repeatable && (
                                <button
                                    type="button"
                                    disabled={isBusy}
                                    onClick={() => void repeatStage()}
                                    className="text-muted-foreground hover:text-foreground flex items-center justify-center gap-2 text-xs font-semibold tracking-tight uppercase disabled:opacity-50"
                                >
                                    <RotateCcw className="size-3.5" /> Issue another bulletin
                                </button>
                            )}
                            {isStageCompleted ? (
                                <div className="bg-primary/10 border-primary/20 flex w-full flex-wrap items-center justify-between gap-3 rounded-xl border p-4">
                                    <div className="text-primary flex items-center gap-3">
                                        <CheckCircle2 className="h-5 w-5" />
                                        <span className="text-xs font-bold tracking-tight uppercase">
                                            Stage Complete
                                        </span>
                                    </div>
                                    {nextStage && (
                                        <Button
                                            className="h-auto min-h-8 max-w-full py-1 text-left whitespace-normal"
                                            nativeButton={false}
                                            render={<Link href={nextStage.url} />}
                                        >
                                            <span>Next stage: {nextStage.name}</span>
                                            <ArrowRight data-icon="inline-end" />
                                        </Button>
                                    )}
                                </div>
                            ) : isStageFuture ? (
                                <Button disabled className="h-12 w-full font-black uppercase">
                                    <Lock /> Locked
                                </Button>
                            ) : (
                                <Button
                                    disabled={!allRequiredUploaded || isUploading || isMarkingComplete}
                                    onClick={() => setCompleteDialog(true)}
                                    className="h-12 w-full text-sm font-bold tracking-tight uppercase shadow-lg transition-all hover:-translate-y-px active:translate-y-0"
                                >
                                    {isMarkingComplete ? <Spinner /> : <CheckCircle2 />}
                                    Mark as Complete
                                </Button>
                            )}
                        </CardFooter>
                    </div>
                </div>
            </div>

            <AlertDialog
                open={confirmDialog.open}
                onOpenChange={(open) => {
                    if (!isUploading) {
                        setConfirmDialog((previous) => ({ ...previous, open }));
                    }
                }}
            >
                <AlertDialogContent className="rounded-2xl">
                    <AlertDialogHeader>
                        <AlertDialogTitle className="text-2xl font-black">Confirm Upload</AlertDialogTitle>
                        <AlertDialogDescription>
                            Attach <strong>{confirmDialog.documentName}</strong> to the blockchain?
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel disabled={isUploading} className="rounded-lg">
                            Wait, go back
                        </AlertDialogCancel>
                        <AlertDialogAction
                            onClick={() => void handleConfirmUpload()}
                            disabled={isUploading}
                            className="rounded-lg px-8"
                        >
                            {isUploading ? <Spinner /> : null}
                            Confirm
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>

            <AlertDialog
                open={completeDialog}
                onOpenChange={(open) => {
                    if (!isMarkingComplete) {
                        setCompleteDialog(open);
                    }
                }}
            >
                <AlertDialogContent className="rounded-2xl">
                    <AlertDialogHeader>
                        <AlertDialogTitle className="text-2xl font-black">
                            {isMarkingComplete ? 'Processing...' : 'Mark Stage as Complete?'}
                        </AlertDialogTitle>
                        <AlertDialogDescription>
                            {isMarkingComplete ? (
                                <span className="flex items-center gap-2">
                                    <Spinner className="h-4 w-4" />
                                    Recording on blockchain. Please wait...
                                </span>
                            ) : (
                                <>
                                    This will finalize{' '}
                                    <strong>{documentGuide?.stage_display_name ?? 'this stage'}</strong> for{' '}
                                    <strong>{procurement.pr_number}</strong> and record it on the blockchain. This
                                    action cannot be undone.
                                </>
                            )}
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel disabled={isMarkingComplete} className="rounded-lg">
                            Cancel
                        </AlertDialogCancel>
                        <AlertDialogAction
                            onClick={() => void handleMarkComplete()}
                            disabled={isMarkingComplete}
                            className="rounded-lg px-8"
                        >
                            {isMarkingComplete ? (
                                <span className="flex items-center gap-2">
                                    <Spinner /> Processing...
                                </span>
                            ) : (
                                'Confirm'
                            )}
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </AppLayout>
    );
}
