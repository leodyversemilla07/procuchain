import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import {
    Select,
    SelectContent,
    SelectGroup,
    SelectItem,
    SelectLabel,
    SelectTrigger,
    SelectValue,
} from '@/components/ui/select';
import { DeliveryDetailsPanel } from '@/components/procurement/stage-upload/delivery-details-panel';
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { useBlockchainJob } from '@/hooks/use-blockchain-job';
import AppLayout from '@/layouts/app-layout';
import type { SharedData } from '@/types';
import {
    getDashboardBreadcrumb,
    getProcurementDetailBreadcrumb,
    getProcurementsListBreadcrumb,
} from '@/utils/breadcrumbs';
import { Head, router, usePage } from '@inertiajs/react';
import { AlertCircle, Blocks, CheckCircle2, FileText, LoaderCircle, RotateCcw, Upload } from 'lucide-react';
import { useRef, useState } from 'react';

interface DocumentOption {
    value: string;
    display_name: string;
    description: string;
}

interface UploadedDocument {
    id: number;
    document_type: string;
    filename: string;
    description: string | null;
    uploaded_at: string;
    blockchain_write_status: string;
    blockchain_write_error: string | null;
    txid: string | null;
}

interface StageUploadProps {
    procurement: {
        pr_number: string;
        title: string;
        stage_value: string;
        current_stage: string | null;
        blockchain_write_status: string;
        delivery_location: string | null;
        delivery_date: string | null;
        delivery_term_days: number | null;
    };
    documentGuide: {
        phase: 'pre-procurement' | 'procurement' | 'post-procurement';
        stage_display_name: string;
        description: string | null;
        is_optional: boolean;
        is_repeatable: boolean;
        required_documents: DocumentOption[];
        optional_documents: DocumentOption[];
    };
    uploadedDocuments: UploadedDocument[];
    workflowInfo: { name: string | null };
}

export default function StageUpload({ procurement, documentGuide, uploadedDocuments, workflowInfo }: StageUploadProps) {
    const [documentType, setDocumentType] = useState('');
    const [description, setDescription] = useState('');
    const [file, setFile] = useState<File | null>(null);
    const fileInputRef = useRef<HTMLInputElement>(null);
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);
    const [stageError, setStageError] = useState('');
    const [isSavingDelivery, setIsSavingDelivery] = useState(false);
    const [deliveryDetailsSaved, setDeliveryDetailsSaved] = useState(
        Boolean(procurement.delivery_location && procurement.delivery_date && procurement.delivery_term_days),
    );
    const [deliveryForm, setDeliveryForm] = useState({
        delivery_location: procurement.delivery_location ?? '',
        delivery_date: procurement.delivery_date ?? '',
        delivery_term_days: procurement.delivery_term_days?.toString() ?? '',
    });
    const { submitAndPoll } = useBlockchainJob();
    const { auth } = usePage<SharedData>().props;
    const role = auth.role ?? auth.user?.role ?? undefined;
    const breadcrumbs = [
        getDashboardBreadcrumb(role),
        getProcurementsListBreadcrumb(role),
        { ...getProcurementDetailBreadcrumb(role, procurement.pr_number), title: procurement.title },
        { title: documentGuide.stage_display_name, href: '#' },
    ];
    const options = [...documentGuide.required_documents, ...documentGuide.optional_documents];
    const selected = options.find((option) => option.value === documentType);
    const hasAllRequiredDocuments = documentGuide.required_documents.every((item) =>
        uploadedDocuments.some(
            (document) => document.document_type === item.value && document.blockchain_write_status === 'done',
        ),
    );
    const canManageCurrentStage = procurement.current_stage === procurement.stage_value;
    const stagePath =
        procurement.stage_value === 'procurement_initiation'
            ? `/bac-secretariat/procurement/${encodeURIComponent(procurement.pr_number)}/${encodeURIComponent(procurement.stage_value)}`
            : `/bac-secretariat/${documentGuide.phase}/${encodeURIComponent(procurement.pr_number)}/${encodeURIComponent(procurement.stage_value)}`;

    async function saveDeliveryDetails() {
        setIsSavingDelivery(true);
        try {
            const formData = new FormData();
            formData.append('delivery_location', deliveryForm.delivery_location);
            formData.append('delivery_date', deliveryForm.delivery_date);
            formData.append('delivery_term_days', deliveryForm.delivery_term_days);
            await submitAndPoll(
                `/bac-secretariat/post-procurement/${encodeURIComponent(procurement.pr_number)}/delivery-details`,
                formData,
            );
            setDeliveryDetailsSaved(true);
            router.reload();
        } catch (error) {
            setStageError(error instanceof Error ? error.message : 'Failed to save delivery details.');
        } finally {
            setIsSavingDelivery(false);
        }
    }

    async function submitUpload(event: React.FormEvent<HTMLFormElement>) {
        event.preventDefault();
        if (!file || !documentType) {
            setErrors({
                document_file: !file ? 'Select a PDF to upload.' : '',
                document_type: !documentType ? 'Select a document type.' : '',
            });
            return;
        }
        setProcessing(true);
        setErrors({});
        const formData = new FormData();
        formData.append('document_type', documentType);
        formData.append('description', description);
        formData.append('document_file', file);
        try {
            await submitAndPoll(`${stagePath}/upload-document`, formData);
            setDocumentType('');
            setDescription('');
            setFile(null);
            if (fileInputRef.current) fileInputRef.current.value = '';
            router.reload({ only: ['uploadedDocuments', 'procurement'] });
        } catch (error) {
            setStageError(error instanceof Error ? error.message : 'Unable to upload this document.');
        } finally {
            setProcessing(false);
        }
    }

    return (
        <AppLayout breadcrumbs={breadcrumbs}>
            <Head title={`${documentGuide.stage_display_name} · ${procurement.pr_number}`} />
            <div className="flex flex-1 flex-col gap-4 p-4 sm:gap-6 sm:p-6">
                <div className="mb-6">
                    <p className="text-muted-foreground text-sm">
                        {procurement.pr_number} · {workflowInfo.name ?? 'Procurement workflow'}
                    </p>
                    <h1 className="mt-1 text-3xl font-semibold tracking-tight">{documentGuide.stage_display_name}</h1>
                    <p className="text-muted-foreground mt-2">{procurement.title}</p>
                </div>

                <div className="grid gap-6 lg:grid-cols-[minmax(0,2fr)_minmax(18rem,1fr)]">
                    <Card>
                        <CardHeader>
                            <CardTitle>Stage documents</CardTitle>
                            <CardDescription>
                                {documentGuide.description ||
                                    'Upload the documents required for this procurement stage.'}
                            </CardDescription>
                        </CardHeader>
                        <CardContent className="space-y-6">
                            {procurement.stage_value === 'notice_to_proceed' && (
                                <DeliveryDetailsPanel
                                    deliveryForm={deliveryForm}
                                    isStageCompleted={!canManageCurrentStage}
                                    deliveryDetailsSaved={deliveryDetailsSaved}
                                    isStageFuture={!canManageCurrentStage}
                                    isSavingDelivery={isSavingDelivery}
                                    onDeliveryFormChange={(field, value) =>
                                        setDeliveryForm((previous) => ({ ...previous, [field]: value }))
                                    }
                                    onSaveDeliveryDetails={saveDeliveryDetails}
                                />
                            )}
                            <form onSubmit={submitUpload} className="space-y-4 rounded-lg border p-4">
                                <div className="grid gap-2">
                                    <label htmlFor="document-type" className="text-sm font-medium">
                                        Document type
                                    </label>
                                    <Select
                                        id="document-type"
                                        items={options.map((option) => ({
                                            value: option.value,
                                            label: option.display_name,
                                        }))}
                                        value={documentType}
                                        onValueChange={(value) => value && setDocumentType(value)}
                                    >
                                        <SelectTrigger className="h-10 w-full">
                                            <SelectValue placeholder="Select a stage document" />
                                        </SelectTrigger>
                                        <SelectContent>
                                            {documentGuide.required_documents.length > 0 && (
                                                <SelectGroup>
                                                    <SelectLabel>Required</SelectLabel>
                                                    {documentGuide.required_documents.map((item) => (
                                                        <SelectItem key={item.value} value={item.value}>
                                                            {item.display_name}
                                                        </SelectItem>
                                                    ))}
                                                </SelectGroup>
                                            )}
                                            {documentGuide.optional_documents.length > 0 && (
                                                <SelectGroup>
                                                    <SelectLabel>Optional</SelectLabel>
                                                    {documentGuide.optional_documents.map((item) => (
                                                        <SelectItem key={item.value} value={item.value}>
                                                            {item.display_name}
                                                        </SelectItem>
                                                    ))}
                                                </SelectGroup>
                                            )}
                                        </SelectContent>
                                    </Select>
                                    {errors.document_type && (
                                        <p className="text-destructive text-sm">{errors.document_type}</p>
                                    )}
                                    {selected && (
                                        <p className="text-muted-foreground text-sm">{selected.description}</p>
                                    )}
                                </div>
                                <div className="grid gap-2">
                                    <label htmlFor="document-file" className="text-sm font-medium">
                                        PDF file
                                    </label>
                                    <Empty className="border bg-muted/20 py-8">
                                        <EmptyHeader>
                                            <EmptyMedia variant="icon">
                                                <Upload aria-hidden="true" />
                                            </EmptyMedia>
                                            <EmptyTitle className="max-w-full truncate">
                                                {file?.name ?? 'Choose a PDF document'}
                                            </EmptyTitle>
                                            <EmptyDescription id="document-file-description">
                                                {file
                                                    ? `${(file.size / (1024 * 1024)).toFixed(1)} MB selected. Choose another file to replace it.`
                                                    : 'PDF only, up to 50 MB. Its integrity hash is published to MultiChain.'}
                                            </EmptyDescription>
                                        </EmptyHeader>
                                        <EmptyContent>
                                            <input
                                                ref={fileInputRef}
                                                id="document-file"
                                                type="file"
                                                accept="application/pdf,.pdf"
                                                onChange={(event) => {
                                                    setFile(event.currentTarget.files?.[0] ?? null);
                                                    setErrors((previous) => ({ ...previous, document_file: '' }));
                                                }}
                                                className="sr-only"
                                                aria-describedby="document-file-description"
                                                required
                                            />
                                            <Button
                                                nativeButton={false}
                                                render={<label htmlFor="document-file" />}
                                                variant="outline"
                                            >
                                                <Upload data-icon="inline-start" />
                                                {file ? 'Replace file' : 'Browse files'}
                                            </Button>
                                        </EmptyContent>
                                    </Empty>
                                    {errors.document_file && (
                                        <p className="text-destructive text-sm">{errors.document_file}</p>
                                    )}
                                </div>
                                <div className="grid gap-2">
                                    <label htmlFor="description" className="text-sm font-medium">
                                        Description <span className="text-muted-foreground">(optional)</span>
                                    </label>
                                    <textarea
                                        id="description"
                                        value={description}
                                        onChange={(event) => setDescription(event.target.value)}
                                        maxLength={500}
                                        rows={2}
                                        className="border-input bg-background rounded-md border px-3 py-2 text-sm"
                                    />
                                    {errors.description && (
                                        <p className="text-destructive text-sm">{errors.description}</p>
                                    )}
                                </div>
                                <Button type="submit" disabled={processing || !file || !documentType}>
                                    {processing ? <LoaderCircle className="animate-spin" /> : <Upload />}
                                    Upload document
                                </Button>
                            </form>

                            <section className="space-y-3">
                                <h2 className="font-medium">Uploaded for this stage</h2>
                                {uploadedDocuments.length === 0 ? (
                                    <p className="text-muted-foreground rounded-lg border border-dashed py-8 text-center text-sm">
                                        No documents uploaded yet.
                                    </p>
                                ) : (
                                    uploadedDocuments.map((document) => {
                                        const option = options.find((item) => item.value === document.document_type);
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
                            </section>
                        </CardContent>
                    </Card>

                    <Card>
                        <CardHeader>
                            <CardTitle className="flex items-center gap-2">
                                <Blocks className="size-4" /> Requirements
                            </CardTitle>
                            <CardDescription>Documents configured for this stage.</CardDescription>
                        </CardHeader>
                        <CardContent className="space-y-5">
                            <RequirementList
                                title="Required"
                                items={documentGuide.required_documents}
                                uploaded={uploadedDocuments}
                            />
                            <RequirementList
                                title="Optional"
                                items={documentGuide.optional_documents}
                                uploaded={uploadedDocuments}
                            />
                        </CardContent>
                    </Card>
                </div>
                {canManageCurrentStage && (
                    <section className="mt-6 flex flex-wrap items-center gap-3">
                        {stageError && <p className="text-destructive w-full text-sm">{stageError}</p>}
                        <Button
                            disabled={
                                processing ||
                                procurement.blockchain_write_status === 'pending' ||
                                !hasAllRequiredDocuments
                            }
                            onClick={() => {
                                setProcessing(true);
                                setStageError('');
                                void submitAndPoll(`${stagePath}/complete`, new FormData())
                                    .then(() =>
                                        router.reload({ only: ['uploadedDocuments', 'procurement', 'workflowInfo'] }),
                                    )
                                    .catch((error: unknown) =>
                                        setStageError(
                                            error instanceof Error ? error.message : 'Unable to complete this stage.',
                                        ),
                                    )
                                    .finally(() => setProcessing(false));
                            }}
                        >
                            {processing ? <LoaderCircle className="animate-spin" /> : <CheckCircle2 />}
                            Complete stage
                        </Button>
                        {documentGuide.is_optional && (
                            <Button
                                variant="outline"
                                disabled={processing || procurement.blockchain_write_status === 'pending'}
                                onClick={() => {
                                    setProcessing(true);
                                    setStageError('');
                                    const formData = new FormData();
                                    formData.append('reason', 'Optional stage skipped.');
                                    void submitAndPoll(`${stagePath}/skip`, formData)
                                        .then(() =>
                                            router.reload({
                                                only: ['uploadedDocuments', 'procurement', 'workflowInfo'],
                                            }),
                                        )
                                        .catch((error: unknown) =>
                                            setStageError(
                                                error instanceof Error ? error.message : 'Unable to skip this stage.',
                                            ),
                                        )
                                        .finally(() => setProcessing(false));
                                }}
                            >
                                Skip optional stage
                            </Button>
                        )}
                        {documentGuide.is_repeatable && (
                            <Button
                                variant="outline"
                                disabled={processing || procurement.blockchain_write_status === 'pending'}
                                onClick={() => {
                                    setProcessing(true);
                                    setStageError('');
                                    const formData = new FormData();
                                    formData.append('reason', 'Additional bulletin required');
                                    void submitAndPoll(
                                        `/bac-secretariat/procurement/${encodeURIComponent(procurement.pr_number)}/${encodeURIComponent(procurement.stage_value)}/repeat`,
                                        formData,
                                    )
                                        .then(() =>
                                            router.reload({
                                                only: ['uploadedDocuments', 'procurement', 'workflowInfo'],
                                            }),
                                        )
                                        .catch((error: unknown) =>
                                            setStageError(
                                                error instanceof Error ? error.message : 'Unable to repeat this stage.',
                                            ),
                                        )
                                        .finally(() => setProcessing(false));
                                }}
                            >
                                {processing ? <LoaderCircle className="animate-spin" /> : <RotateCcw />}
                                Issue another bulletin
                            </Button>
                        )}
                    </section>
                )}
            </div>
        </AppLayout>
    );
}

function RequirementList({
    title,
    items,
    uploaded,
}: {
    title: string;
    items: DocumentOption[];
    uploaded: UploadedDocument[];
}) {
    return (
        <section>
            <h2 className="mb-2 text-sm font-medium">{title} documents</h2>
            {items.length === 0 ? (
                <p className="text-muted-foreground text-sm">None configured.</p>
            ) : (
                <ul className="space-y-2">
                    {items.map((item) => {
                        const isUploaded = uploaded.some(
                            (document) =>
                                document.document_type === item.value && document.blockchain_write_status === 'done',
                        );
                        return (
                            <li key={item.value} className="flex items-start gap-2 text-sm">
                                {isUploaded ? (
                                    <CheckCircle2 className="mt-0.5 size-4 text-primary" />
                                ) : (
                                    <FileText className="text-muted-foreground mt-0.5 size-4" />
                                )}
                                <span>{item.display_name}</span>
                            </li>
                        );
                    })}
                </ul>
            )}
        </section>
    );
}
