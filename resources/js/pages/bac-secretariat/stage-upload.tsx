import { CompletionDialog } from '@/components/procurement/stage-upload/completion-dialog';
import { DeliveryDetailsPanel } from '@/components/procurement/stage-upload/delivery-details-panel';
import { DocumentUploadList } from '@/components/procurement/stage-upload/document-upload-list';
import { StageCompletionFooter } from '@/components/procurement/stage-upload/stage-completion-footer';
import type { ConfirmDialogState, StageUploadProcurement } from '@/components/procurement/stage-upload/types';
import { UploadConfirmDialog } from '@/components/procurement/stage-upload/upload-confirm-dialog';
import { WorkflowProgressPanel } from '@/components/procurement/stage-upload/workflow-progress-panel';
import { HeroCard } from '@/components/hero-card';
import { Badge } from '@/components/ui/badge';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { useBlockchainJob } from '@/hooks/use-blockchain-job';
import { useStageActions } from '@/hooks/use-stage-actions';
import AppLayout from '@/layouts/app-layout';
import {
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
import { Head, router, usePage } from '@inertiajs/react';
import { AlertCircle, CheckCircle2, FileCheck2, FileText, LoaderCircle, RotateCcw } from 'lucide-react';
import { useCallback, useMemo, useState } from 'react';
import { toast } from 'sonner';

interface StageUploadProps {
    procurement: StageUploadProcurement & {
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
    const [nextStageInfo, setNextStageInfo] = useState<{ name: string; url: string } | null>(null);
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

    const uploadedRequiredCount = getUploadedRequiredCount(documentGuide, publishedDocumentTypes);
    const uploadedOptionalCount = getUploadedOptionalCount(documentGuide, publishedDocumentTypes);
    const completionPercentage = getStageCompletionPercentage(documentGuide, uploadedRequiredCount);
    const allRequiredUploaded = hasUploadedAllRequiredDocuments(documentGuide, uploadedRequiredCount);
    const isBusy = isUploading || isMarkingComplete || procurement.blockchain_write_status === 'pending';

    const handleMarkComplete = useCallback(async () => {
        setCompleteDialog(false);
        setIsMarkingComplete(true);
        setStageError('');
        const loadingToast = toast.loading('Recording on blockchain...');
        try {
            const result = await submitAndPoll(
                actions.complete({ pr_number: procurement.pr_number, stage: stageValue }).url,
                new FormData(),
            );
            toast.success('Stage marked as complete!', { id: loadingToast });
            const blockchain = result.result as { next_stage_name?: string; next_stage_url?: string } | undefined;
            if (blockchain?.next_stage_name && blockchain.next_stage_url) {
                setNextStageInfo({ name: blockchain.next_stage_name, url: blockchain.next_stage_url });
            }
            router.reload();
        } catch (error) {
            toast.error('Failed to mark stage as complete', {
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
            toast.error('No file selected');
            return;
        }
        setConfirmDialog({ open: true, documentValue, documentName });
    };

    const handleConfirmUpload = useCallback(async () => {
        const file = files[confirmDialog.documentValue];
        if (!file) {
            return;
        }

        const uploadToast = toast.loading('Uploading document...');
        setIsUploading(true);
        setConfirmDialog((previous) => ({ ...previous, open: false }));

        const formData = new FormData();
        formData.append('document_file', file);
        formData.append('document_type', confirmDialog.documentValue);
        formData.append('description', confirmDialog.documentName);

        try {
            await submitAndPoll(actions.upload({ pr_number: procurement.pr_number, stage: stageValue }).url, formData);
            toast.success('Document uploaded successfully!', { id: uploadToast });
            setFiles((previous) => ({ ...previous, [confirmDialog.documentValue]: null }));
            router.reload({ only: ['uploadedDocuments', 'procurement', 'workflowInfo'] });
        } catch (error) {
            toast.error('Upload failed', {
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
            toast.success('Delivery details saved');
            setDeliveryDetailsSaved(true);
            router.reload({ only: ['procurement'] });
        } catch (error) {
            toast.error('Failed to save delivery details', {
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
        const loadingToast = toast.loading('Skipping stage...');
        try {
            const formData = new FormData();
            formData.append('reason', 'Optional stage skipped.');
            await submitAndPoll(actions.skip({ pr_number: procurement.pr_number, stage: stageValue }).url, formData);
            toast.success('Stage skipped', { id: loadingToast });
            router.reload({ only: ['uploadedDocuments', 'procurement', 'workflowInfo'] });
        } catch (error) {
            toast.error('Failed to skip this stage', {
                id: loadingToast,
                description: error instanceof Error ? error.message : undefined,
            });
            setStageError(error instanceof Error ? error.message : 'Unable to skip this stage.');
        }
    }, [actions, procurement.pr_number, stageValue, submitAndPoll]);

    const repeatStage = useCallback(async () => {
        setStageError('');
        const loadingToast = toast.loading('Issuing another bulletin...');
        try {
            const formData = new FormData();
            formData.append('reason', 'Additional bulletin required');
            await submitAndPoll(actions.repeat({ pr_number: procurement.pr_number, stage: stageValue }).url, formData);
            toast.success('Another bulletin was issued', { id: loadingToast });
            router.reload({ only: ['uploadedDocuments', 'procurement', 'workflowInfo'] });
        } catch (error) {
            toast.error('Failed to issue another bulletin', {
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
                    <WorkflowProgressPanel
                        procurement={procurement}
                        workflowInfo={workflowInfo}
                        documentGuide={documentGuide}
                        completionPercentage={completionPercentage}
                        uploadedRequiredCount={uploadedRequiredCount}
                        uploadedOptionalCount={uploadedOptionalCount}
                    >
                        {procurement.stage_value === 'notice_to_proceed' && (
                            <DeliveryDetailsPanel
                                deliveryForm={deliveryForm}
                                isStageCompleted={isStageCompleted}
                                deliveryDetailsSaved={deliveryDetailsSaved}
                                isStageFuture={isStageFuture}
                                isSavingDelivery={isSavingDelivery}
                                onDeliveryFormChange={handleDeliveryFormChange}
                                onSaveDeliveryDetails={handleSaveDeliveryDetails}
                            />
                        )}
                    </WorkflowProgressPanel>

                    <div className="flex flex-col gap-6 lg:col-span-2">
                        <DocumentUploadList
                            documentGuide={documentGuide}
                            uploadedDocuments={publishedDocumentTypes}
                            files={files}
                            dragging={dragging}
                            isStageCompleted={isStageCompleted}
                            isStageFuture={isStageFuture}
                            isUploading={isUploading}
                            onFileChange={handleFileChange}
                            onDragStateChange={handleDragStateChange}
                            onFileDrop={handleFileDrop}
                            onRemoveFile={handleRemoveFile}
                            onUploadClick={handleUploadClick}
                        />

                        <UploadedDocumentsCard documents={uploadedDocuments} documentGuide={documentGuide} />

                        <StageCompletionFooter
                            isStageCompleted={isStageCompleted}
                            isStageFuture={isStageFuture}
                            nextStageInfo={nextStageInfo}
                            allRequiredUploaded={allRequiredUploaded}
                            isUploading={isUploading}
                            isMarkingComplete={isMarkingComplete}
                            onMarkComplete={() => setCompleteDialog(true)}
                        >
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
                        </StageCompletionFooter>
                    </div>
                </div>
            </div>

            <UploadConfirmDialog
                dialog={confirmDialog}
                isUploading={isUploading}
                onOpenChange={(open) => {
                    if (!isUploading) {
                        setConfirmDialog((previous) => ({ ...previous, open }));
                    }
                }}
                onConfirm={() => void handleConfirmUpload()}
            />

            <CompletionDialog
                open={completeDialog}
                isMarkingComplete={isMarkingComplete}
                stageName={documentGuide?.stage_display_name ?? 'this stage'}
                prNumber={procurement.pr_number}
                onOpenChange={(open) => {
                    if (!isMarkingComplete) {
                        setCompleteDialog(open);
                    }
                }}
                onConfirm={() => void handleMarkComplete()}
            />
        </AppLayout>
    );
}

function UploadedDocumentsCard({
    documents,
    documentGuide,
}: {
    documents: UploadedDocument[];
    documentGuide?: DocumentGuide;
}) {
    const options = [...(documentGuide?.required_documents ?? []), ...(documentGuide?.optional_documents ?? [])];

    return (
        <Card>
            <CardHeader>
                <CardTitle>Uploaded for this stage</CardTitle>
                <CardDescription>Documents published to the blockchain for this procurement stage.</CardDescription>
            </CardHeader>
            <CardContent className="space-y-3">
                {documents.length === 0 ? (
                    <p className="text-muted-foreground rounded-lg border border-dashed py-8 text-center text-sm">
                        No documents uploaded yet.
                    </p>
                ) : (
                    documents.map((document) => {
                        const option = options.find((item) => item.value === document.document_type);
                        return (
                            <article
                                key={document.id}
                                className="flex flex-wrap items-center gap-3 rounded-lg border p-3"
                            >
                                <FileText className="text-muted-foreground size-5" />
                                <div className="min-w-0 flex-1">
                                    <p className="font-medium">{option?.display_name ?? document.document_type}</p>
                                    <p className="text-muted-foreground truncate text-sm">{document.filename}</p>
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
    );
}
