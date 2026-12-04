import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import BacSecretariatLayout from '@/layouts/bac-secretariat-layout';
import { Head, Link } from '@inertiajs/react';
import { ArrowLeft, Blocks, Check, Circle, Clock3, FileText, ShieldCheck } from 'lucide-react';

interface ProcurementDetail {
    id: string;
    title: string;
    status: {
        stage: string | null;
        current_status: string | null;
        progress: number;
        total_stages: number;
    };
    details: {
        pr_number: string;
        app_reference: string | null;
        title: string;
        description: string | null;
        abc_amount: string;
        funding_source: string | null;
        category: string;
        procurement_mode: string;
        office: string | null;
        end_user: string | null;
        prepared_by: string | null;
        created_at: string | null;
    };
    stages: {
        stage: string;
        status: string;
        entered_at: string;
        completed_at: string | null;
        user_name: string | null;
        txid: string | null;
    }[];
    documents: {
        id: number;
        document_type: string;
        stage: string;
        filename: string;
        file_key: string;
        description: string | null;
        uploaded_at: string;
        txid: string | null;
        blockchain_write_status: string;
        blockchain_write_error: string | null;
    }[];
    blockchain_write_status: string;
    blockchain_write_error: string | null;
}

interface Workflow {
    mode: string | null;
    name: string | null;
    stages: {
        value: string;
        display_name: string;
        is_completed: boolean;
        is_current: boolean;
        is_optional: boolean;
    }[];
}

export default function ShowProcurement({
    procurement,
    workflow,
    listUrl,
}: {
    procurement: ProcurementDetail;
    workflow: Workflow;
    listUrl: string;
}) {
    const details = procurement.details;

    return (
        <BacSecretariatLayout breadcrumbs={[{ title: 'Procurements', href: listUrl }]}>
            <Head title={`${details.pr_number} · Procurement`} />
            <div className="flex flex-1 flex-col gap-4 p-4 sm:gap-6 sm:p-6">
                <div className="mb-6">
                    <Button
                        nativeButton={false}
                        variant="ghost"
                        render={<Link href={listUrl} />}
                        className="mb-3 -ml-3"
                    >
                        <ArrowLeft /> Back to procurements
                    </Button>
                    <div className="flex flex-wrap items-start justify-between gap-4">
                        <div>
                            <p className="text-muted-foreground text-sm">{details.pr_number}</p>
                            <h1 className="mt-1 text-3xl font-semibold tracking-tight">{details.title}</h1>
                            <p className="text-muted-foreground mt-2 text-sm">
                                {details.category.replaceAll('_', ' ')} ·{' '}
                                {details.procurement_mode.replaceAll('_', ' ')}
                            </p>
                        </div>
                        <Badge variant={procurement.blockchain_write_status === 'done' ? 'default' : 'outline'}>
                            {procurement.blockchain_write_status === 'done'
                                ? 'Published to blockchain'
                                : 'Blockchain publication pending'}
                        </Badge>
                        <Button
                            nativeButton={false}
                            variant="outline"
                            render={
                                <Link href={`/procurements/${encodeURIComponent(details.pr_number)}/corrections`} />
                            }
                        >
                            Correct metadata
                        </Button>
                        <Button
                            nativeButton={false}
                            variant="outline"
                            render={
                                <Link href={`/procurement/${encodeURIComponent(details.pr_number)}/verification`} />
                            }
                        >
                            <ShieldCheck /> Verify procurement
                        </Button>
                    </div>
                </div>

                {procurement.blockchain_write_error && (
                    <p role="alert" className="text-destructive mb-4 text-sm">
                        {procurement.blockchain_write_error}
                    </p>
                )}

                <div className="grid gap-6 lg:grid-cols-[minmax(0,2fr)_minmax(18rem,1fr)]">
                    <div className="space-y-6">
                        <Card>
                            <CardHeader>
                                <CardTitle>Procurement details</CardTitle>
                                <CardDescription>Initiation information recorded for this request.</CardDescription>
                            </CardHeader>
                            <CardContent>
                                <dl className="grid gap-x-6 gap-y-4 sm:grid-cols-2">
                                    <Detail label="APP reference" value={details.app_reference} />
                                    <Detail
                                        label="Approved budget (ABC)"
                                        value={`₱${Number(details.abc_amount).toLocaleString('en-PH', { minimumFractionDigits: 2 })}`}
                                    />
                                    <Detail label="Funding source" value={details.funding_source} />
                                    <Detail label="Office" value={details.office} />
                                    <Detail label="End user" value={details.end_user} />
                                    <Detail label="Prepared by" value={details.prepared_by} />
                                    <div className="sm:col-span-2">
                                        <dt className="text-muted-foreground text-sm">Description</dt>
                                        <dd className="mt-1 whitespace-pre-wrap text-sm">
                                            {details.description || '—'}
                                        </dd>
                                    </div>
                                </dl>
                            </CardContent>
                        </Card>

                        <Card>
                            <CardHeader>
                                <CardTitle>Workflow</CardTitle>
                                <CardDescription>{workflow.name ?? 'Configured procurement workflow'}</CardDescription>
                            </CardHeader>
                            <CardContent>
                                {workflow.stages.length === 0 ? (
                                    <p className="text-muted-foreground text-sm">
                                        No workflow stages are configured for this mode.
                                    </p>
                                ) : (
                                    <ol className="space-y-4">
                                        {workflow.stages.map((stage) => {
                                            const record = procurement.stages.find(
                                                (item) => item.stage === stage.value,
                                            );
                                            return (
                                                <li key={stage.value} className="flex gap-3">
                                                    <span className="mt-0.5 text-primary">
                                                        {stage.is_completed ? (
                                                            <Check className="size-4" />
                                                        ) : stage.is_current ? (
                                                            <Clock3 className="size-4" />
                                                        ) : (
                                                            <Circle className="size-4" />
                                                        )}
                                                    </span>
                                                    <div className="min-w-0 flex-1">
                                                        <div className="flex flex-wrap items-center gap-2">
                                                            <p className="font-medium">{stage.display_name}</p>
                                                            {stage.is_optional && (
                                                                <Badge variant="outline">Optional</Badge>
                                                            )}
                                                            {stage.is_current && <Badge>Current stage</Badge>}
                                                        </div>
                                                        <p className="text-muted-foreground mt-1 text-sm">
                                                            {record
                                                                ? `${record.status.replaceAll('_', ' ')} · ${new Date(record.entered_at).toLocaleString()}`
                                                                : 'Not started'}
                                                        </p>
                                                        {stage.is_current && (
                                                            <Button
                                                                nativeButton={false}
                                                                variant="link"
                                                                className="mt-1 h-auto p-0"
                                                                render={
                                                                    <Link
                                                                        href={stageUrl(procurement.id, stage.value)}
                                                                    />
                                                                }
                                                            >
                                                                Manage stage documents
                                                            </Button>
                                                        )}
                                                    </div>
                                                </li>
                                            );
                                        })}
                                    </ol>
                                )}
                            </CardContent>
                        </Card>
                    </div>

                    <div className="space-y-6">
                        <Card>
                            <CardHeader>
                                <CardTitle className="flex items-center gap-2">
                                    <Blocks className="size-4" /> Publication
                                </CardTitle>
                            </CardHeader>
                            <CardContent className="space-y-3 text-sm">
                                <Detail
                                    label="Status"
                                    value={procurement.blockchain_write_status.replaceAll('_', ' ')}
                                />
                                <Detail
                                    label="Current procurement status"
                                    value={procurement.status.current_status?.replaceAll('_', ' ') ?? null}
                                />
                                <Detail
                                    label="Started"
                                    value={details.created_at ? new Date(details.created_at).toLocaleString() : null}
                                />
                            </CardContent>
                        </Card>
                        <Card>
                            <CardHeader>
                                <CardTitle className="flex items-center gap-2">
                                    <FileText className="size-4" /> Documents
                                </CardTitle>
                                <CardDescription>
                                    {procurement.documents.length} uploaded document
                                    {procurement.documents.length === 1 ? '' : 's'}.
                                </CardDescription>
                            </CardHeader>
                            <CardContent className="space-y-3">
                                {procurement.documents.length === 0 ? (
                                    <p className="text-muted-foreground text-sm">No documents have been uploaded.</p>
                                ) : (
                                    procurement.documents.map((document) => (
                                        <article
                                            key={document.id}
                                            className="space-y-1 border-b pb-3 last:border-0 last:pb-0"
                                        >
                                            <div className="flex items-start justify-between gap-2">
                                                <div className="min-w-0">
                                                    <p className="font-medium">
                                                        {document.document_type.replaceAll('_', ' ')}
                                                    </p>
                                                    <p className="text-muted-foreground truncate text-sm">
                                                        {document.filename}
                                                    </p>
                                                    {document.blockchain_write_status === 'done' && (
                                                        <a
                                                            href={documentViewerUrl(document.file_key)}
                                                            target="_blank"
                                                            rel="noreferrer"
                                                            className="text-primary mt-1 inline-block text-sm underline underline-offset-4"
                                                        >
                                                            View PDF
                                                        </a>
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
                                                    {document.blockchain_write_status === 'done'
                                                        ? 'Published'
                                                        : document.blockchain_write_status === 'failed'
                                                          ? 'Failed'
                                                          : 'Publishing'}
                                                </Badge>
                                            </div>
                                            <p className="text-muted-foreground text-xs">
                                                {document.stage.replaceAll('_', ' ')} ·{' '}
                                                {new Date(document.uploaded_at).toLocaleString()}
                                            </p>
                                            {document.txid && (
                                                <p className="text-muted-foreground break-all font-mono text-[11px]">
                                                    TX {document.txid}
                                                </p>
                                            )}
                                            {document.blockchain_write_error && (
                                                <p className="text-destructive text-xs">
                                                    {document.blockchain_write_error}
                                                </p>
                                            )}
                                        </article>
                                    ))
                                )}
                            </CardContent>
                        </Card>
                    </div>
                </div>
            </div>
        </BacSecretariatLayout>
    );
}

function Detail({ label, value }: { label: string; value: string | null }) {
    return (
        <div>
            <dt className="text-muted-foreground text-sm">{label}</dt>
            <dd className="mt-1 font-medium">{value || '—'}</dd>
        </div>
    );
}

function stageUrl(prNumber: string, stage: string) {
    if (stage === 'procurement_initiation') {
        return `/bac-secretariat/procurement/${encodeURIComponent(prNumber)}/${encodeURIComponent(stage)}`;
    }

    const phase =
        stage === 'pre_procurement_conference' || stage === 'bidding_documents'
            ? 'pre-procurement'
            : stage === 'notice_to_proceed' || stage === 'contract_implementation' || stage === 'contract_completion'
              ? 'post-procurement'
              : 'procurement';

    return `/bac-secretariat/${phase}/${encodeURIComponent(prNumber)}/${encodeURIComponent(stage)}`;
}

function documentViewerUrl(fileKey: string) {
    return `/pdf-viewer/${fileKey.split('/').map(encodeURIComponent).join('/')}`;
}
