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
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Input } from '@/components/ui/input';
import {
    Pagination,
    PaginationContent,
    PaginationEllipsis,
    PaginationItem,
    PaginationLink,
    PaginationNext,
    PaginationPrevious,
} from '@/components/ui/pagination';
import {
    Select,
    SelectContent,
    SelectGroup,
    SelectItem,
    SelectLabel,
    SelectTrigger,
    SelectValue,
} from '@/components/ui/select';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AppLayout from '@/layouts/app-layout';
import { Head, Link, router, usePage, usePoll } from '@inertiajs/react';
import { cn } from 'cn';
import { formatDistanceToNow, parseISO } from 'date-fns';
import { AlertTriangle, FileSearch, ShieldAlert, Wrench } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { toast } from '@/components/ui/toast';

interface BreachRecord {
    id: number;
    record_id: number | null;
    stream: string;
    stream_key: string;
    txid: string | null;
    violation_type: string;
    severity: string;
    field_differences: Array<{ field: string; old_value: unknown; new_value: unknown }> | null;
    mirror_snapshot: Record<string, unknown> | null;
    chain_snapshot: Record<string, unknown> | null;
    recovery_status: string;
    recovered_at: string | null;
    verification_run_id: string | null;
    created_at: string;
}

interface PageLink {
    url: string | null;
    label: string;
    active: boolean;
}

interface PaginatedBreaches {
    data: BreachRecord[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    links: PageLink[];
}

interface VerificationStatus {
    status: 'idle' | 'queued' | 'running' | 'completed' | 'failed';
    run_id?: string;
    error?: string;
    result?: {
        run_id?: string;
        verified?: number;
        restored?: number;
        failed?: number;
        violations?: Record<string, number>;
    };
}

interface PageProps {
    breaches: PaginatedBreaches;
    filters: {
        violation_type: string | null;
        stream: string | null;
        status: string | null;
        pr_number: string | null;
    };
    breachTypes: Record<string, string>;
    streams: Record<string, string>;
    stats: { total: number; unresolved: number; critical: number; high: number };
    status?: string;
    error?: string;
    verificationStatus: VerificationStatus;
    [key: string]: unknown;
}

const severityVariant: Record<string, 'default' | 'secondary' | 'destructive' | 'outline'> = {
    critical: 'destructive',
    high: 'default',
    medium: 'secondary',
    low: 'outline',
};

const statusItems = [
    { value: 'all', label: 'All statuses' },
    { value: 'pending', label: 'Pending' },
    { value: 'restored', label: 'Restored' },
    { value: 'failed', label: 'Failed' },
    { value: 'skipped', label: 'Skipped' },
];

export default function IntegrityBreaches({ breaches, filters, breachTypes, streams, stats }: PageProps) {
    const { status: flashStatus, error: flashError, verificationStatus } = usePage<PageProps>().props;
    const [violationType, setViolationType] = useState(filters.violation_type ?? '');
    const [stream, setStream] = useState(filters.stream ?? '');
    const [status, setStatus] = useState(filters.status ?? 'pending');
    const [prNumber, setPrNumber] = useState(filters.pr_number ?? '');
    const [repairPrOpen, setRepairPrOpen] = useState(false);
    const [repairingPr, setRepairingPr] = useState(false);
    const [repairingBreachId, setRepairingBreachId] = useState<number | null>(null);
    const [verifyDialogOpen, setVerifyDialogOpen] = useState(false);
    const [verifying, setVerifying] = useState(false);
    const progressToastRef = useRef<string | null>(null);
    const lastResultRunRef = useRef<string | null>(null);
    const { start, stop } = usePoll(3000, { only: ['verificationStatus', 'breaches', 'stats'] }, { autoStart: false });

    useEffect(() => {
        if (verificationStatus.status === 'queued' || verificationStatus.status === 'running') {
            setVerifying(true);
            if (progressToastRef.current === null) {
                progressToastRef.current = toast.add({
                    type: 'info',
                    title: 'Verification in progress…',
                    description: 'Checking procurement records against MultiChain and repairing supported breaches.',
                    timeout: 0,
                });
            }
            start();
            return;
        }

        stop();
        setVerifying(false);
        if (progressToastRef.current !== null) {
            toast.close(progressToastRef.current);
            progressToastRef.current = null;
        }

        if (verificationStatus.status === 'completed' && verificationStatus.result) {
            const runId = verificationStatus.result.run_id ?? verificationStatus.run_id ?? null;
            if (runId !== null && lastResultRunRef.current === runId) return;
            lastResultRunRef.current = runId;
            const result = verificationStatus.result;
            const breachCount = Object.values(result.violations ?? {}).reduce<number>(
                (total, count) => total + count,
                0,
            );
            toast.add({
                type: 'success',
                title: 'Verification complete',
                description: `${result.verified ?? 0} records checked, ${breachCount} breaches found, ${result.restored ?? 0} restored, ${result.failed ?? 0} unresolved.`,
            });
        } else if (verificationStatus.status === 'failed') {
            toast.add({
                type: 'error',
                title: 'Verification failed',
                description: verificationStatus.error ?? 'An unexpected error occurred.',
            });
        }
    }, [verificationStatus, start, stop]);

    useEffect(() => {
        if (flashStatus) toast.add({ type: 'success', title: flashStatus });
        if (flashError) toast.add({ type: 'error', title: flashError });
    }, [flashStatus, flashError]);

    const repairBreach = (id: number) => {
        router.post(
            `/admin/integrity-breaches/${id}/repair`,
            {},
            {
                preserveScroll: true,
                onStart: () => setRepairingBreachId(id),
                onFinish: () => setRepairingBreachId(null),
            },
        );
    };

    const verifyAndRepairAll = () => {
        setVerifyDialogOpen(false);
        setVerifying(true);
        progressToastRef.current = toast.add({
            type: 'info',
            title: 'Verification in progress…',
            description: 'Checking procurement records against MultiChain and repairing supported breaches.',
            timeout: 0,
        });
        router.post(
            '/admin/integrity-breaches/verify-and-repair',
            {},
            {
                preserveScroll: true,
                onSuccess: () => start(),
                onError: () => {
                    stop();
                    setVerifying(false);
                    if (progressToastRef.current !== null) {
                        toast.close(progressToastRef.current);
                        progressToastRef.current = null;
                    }
                    toast.add({ type: 'error', title: 'Could not start integrity verification.' });
                },
            },
        );
    };

    const applyFilters = () => {
        const query: Record<string, string> = {};
        if (violationType) query.violation_type = violationType;
        if (stream) query.stream = stream;
        if (status) query.status = status;
        if (prNumber) query.pr_number = prNumber;
        router.get('/admin/integrity-breaches', query, { preserveState: true, replace: true });
    };

    const clearFilters = () => {
        setViolationType('');
        setStream('');
        setStatus('pending');
        setPrNumber('');
        router.get('/admin/integrity-breaches', { status: 'pending' }, { preserveState: true, replace: true });
    };

    const repairPr = () => {
        router.post(
            '/admin/integrity-breaches/repair-pr',
            { pr_number: prNumber },
            {
                preserveScroll: true,
                onStart: () => setRepairingPr(true),
                onFinish: () => setRepairingPr(false),
            },
        );
    };

    const violationTypeItems = [
        { value: null, label: 'All violation types' },
        ...Object.entries(breachTypes).map(([value, label]) => ({ value, label })),
    ];
    const streamItems = [
        { value: null, label: 'All streams' },
        ...Object.entries(streams).map(([value, label]) => ({ value, label })),
    ];
    const canRepairPr = status === 'pending' && /^PR-\d{4}-\d{3}(-\d{4})?$/.test(prNumber);

    return (
        <AppLayout
            breadcrumbs={[
                { title: 'Admin', href: '/admin/dashboard' },
                { title: 'Integrity Breaches', href: '/admin/integrity-breaches' },
            ]}
        >
            <Head title="Integrity Breaches" />
            <div className="flex h-full flex-1 flex-col gap-4 p-4 sm:gap-6 sm:p-6">
                <HeroCard
                    icon={ShieldAlert}
                    title="Integrity Breaches"
                    description="Review unresolved differences between normalized procurement records and their blockchain source records."
                />
                <div className="grid grid-cols-1 gap-3 p-0 sm:grid-cols-2 sm:gap-4 lg:grid-cols-4">
                    {[
                        {
                            label: 'Open Breaches',
                            value: stats.total,
                            icon: AlertTriangle,
                            iconClassName: 'bg-destructive/10 text-destructive',
                        },
                        {
                            label: 'Unresolved',
                            value: stats.unresolved,
                            icon: FileSearch,
                            iconClassName: 'bg-secondary',
                        },
                        {
                            label: 'Critical',
                            value: stats.critical,
                            icon: ShieldAlert,
                            iconClassName: 'bg-destructive/10 text-destructive',
                        },
                        { label: 'High', value: stats.high, icon: AlertTriangle, iconClassName: 'bg-secondary' },
                    ].map(({ label, value, icon: Icon, iconClassName }) => (
                        <Card key={label} className="shadow-sm">
                            <CardContent className="p-3 sm:p-4">
                                <div className="flex items-center justify-between">
                                    <div>
                                        <p className="text-muted-foreground text-xs font-medium sm:text-sm">{label}</p>
                                        <p className="text-xl font-bold sm:text-2xl">{value}</p>
                                    </div>
                                    <div className={cn('rounded-full p-1.5 sm:p-2', iconClassName)}>
                                        <Icon />
                                    </div>
                                </div>
                            </CardContent>
                        </Card>
                    ))}
                </div>
                <Card>
                    <CardHeader>
                        <CardTitle className="text-base">Filters</CardTitle>
                    </CardHeader>
                    <CardContent className="flex flex-wrap items-center gap-3">
                        <Select
                            items={violationTypeItems}
                            value={violationType || null}
                            onValueChange={(value) => setViolationType(value ?? '')}
                        >
                            <SelectTrigger className="w-full max-w-48" aria-label="Filter by violation type">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectGroup>
                                    <SelectLabel>Violation types</SelectLabel>
                                    {violationTypeItems.map((item) => (
                                        <SelectItem key={item.value} value={item.value}>
                                            {item.label}
                                        </SelectItem>
                                    ))}
                                </SelectGroup>
                            </SelectContent>
                        </Select>
                        <Select
                            items={streamItems}
                            value={stream || null}
                            onValueChange={(value) => setStream(value ?? '')}
                        >
                            <SelectTrigger className="w-full max-w-48" aria-label="Filter by stream">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectGroup>
                                    <SelectLabel>Streams</SelectLabel>
                                    {streamItems.map((item) => (
                                        <SelectItem key={item.value} value={item.value}>
                                            {item.label}
                                        </SelectItem>
                                    ))}
                                </SelectGroup>
                            </SelectContent>
                        </Select>
                        <Select
                            items={statusItems}
                            value={status}
                            onValueChange={(value) => setStatus(value ?? 'pending')}
                        >
                            <SelectTrigger className="w-full max-w-48" aria-label="Filter by status">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectGroup>
                                    <SelectLabel>Statuses</SelectLabel>
                                    {statusItems.map((item) => (
                                        <SelectItem key={item.value} value={item.value}>
                                            {item.label}
                                        </SelectItem>
                                    ))}
                                </SelectGroup>
                            </SelectContent>
                        </Select>
                        <Input
                            value={prNumber}
                            onChange={(event) => setPrNumber(event.target.value)}
                            onKeyDown={(event) => event.key === 'Enter' && applyFilters()}
                            placeholder="PR number"
                            className="w-48"
                        />
                        <Button onClick={applyFilters}>Apply</Button>
                        <Button variant="outline" onClick={clearFilters}>
                            Clear
                        </Button>
                        <AlertDialog open={verifyDialogOpen} onOpenChange={setVerifyDialogOpen}>
                            <AlertDialogTrigger
                                render={<Button variant="destructive" disabled={verifying} />}
                                nativeButton={true}
                            >
                                <Wrench data-icon="inline-start" />
                                {verifying ? 'Running…' : 'Verify & Repair All'}
                            </AlertDialogTrigger>
                            <AlertDialogContent>
                                <AlertDialogHeader>
                                    <AlertDialogTitle>Verify and repair all procurement records?</AlertDialogTitle>
                                    <AlertDialogDescription>
                                        The application will compare all supported procurement streams with the mirror,
                                        then synchronize from MultiChain and recheck supported violations. Unsupported
                                        or unresolved records will remain flagged for manual review.
                                    </AlertDialogDescription>
                                </AlertDialogHeader>
                                <AlertDialogFooter>
                                    <AlertDialogCancel>Cancel</AlertDialogCancel>
                                    <AlertDialogAction onClick={verifyAndRepairAll} disabled={verifying}>
                                        Start verification
                                    </AlertDialogAction>
                                </AlertDialogFooter>
                            </AlertDialogContent>
                        </AlertDialog>
                        {canRepairPr && (
                            <AlertDialog open={repairPrOpen} onOpenChange={setRepairPrOpen}>
                                <AlertDialogTrigger
                                    render={<Button variant="destructive" disabled={repairingPr} />}
                                    nativeButton={true}
                                >
                                    {repairingPr ? 'Repairing…' : `Repair PR ${prNumber}`}
                                </AlertDialogTrigger>
                                <AlertDialogContent>
                                    <AlertDialogHeader>
                                        <AlertDialogTitle>Repair PR {prNumber} from MultiChain?</AlertDialogTitle>
                                        <AlertDialogDescription>
                                            The Rust app will sync records from the blockchain and mark only verified,
                                            resolved violations as restored. Other violation types will require manual
                                            review.
                                        </AlertDialogDescription>
                                    </AlertDialogHeader>
                                    <AlertDialogFooter>
                                        <AlertDialogCancel>Cancel</AlertDialogCancel>
                                        <AlertDialogAction
                                            onClick={repairPr}
                                            disabled={repairingPr}
                                            className="bg-destructive text-destructive-foreground hover:bg-destructive/90"
                                        >
                                            Repair PR
                                        </AlertDialogAction>
                                    </AlertDialogFooter>
                                </AlertDialogContent>
                            </AlertDialog>
                        )}
                    </CardContent>
                </Card>
                <Card>
                    <CardHeader>
                        <CardTitle className="text-base">{breaches.total.toLocaleString()} breach records</CardTitle>
                    </CardHeader>
                    <CardContent className="p-0">
                        {breaches.data.length === 0 ? (
                            <Empty className="py-16">
                                <EmptyMedia>
                                    <ShieldAlert className="h-12 w-12" />
                                </EmptyMedia>
                                <EmptyHeader>
                                    <EmptyTitle>No integrity breaches</EmptyTitle>
                                    <EmptyDescription>No records match these filters.</EmptyDescription>
                                </EmptyHeader>
                            </Empty>
                        ) : (
                            <Table>
                                <TableHeader>
                                    <TableRow>
                                        <TableHead>Detected</TableHead>
                                        <TableHead>Severity</TableHead>
                                        <TableHead>Violation</TableHead>
                                        <TableHead>Stream / PR</TableHead>
                                        <TableHead>Transaction</TableHead>
                                        <TableHead>Status</TableHead>
                                        <TableHead className="text-right">Actions</TableHead>
                                    </TableRow>
                                </TableHeader>
                                <TableBody>
                                    {breaches.data.map((breach) => (
                                        <TableRow key={breach.id}>
                                            <TableCell className="whitespace-nowrap" title={breach.created_at}>
                                                {formatDistanceToNow(parseISO(breach.created_at), { addSuffix: true })}
                                            </TableCell>
                                            <TableCell>
                                                <Badge variant={severityVariant[breach.severity] ?? 'outline'}>
                                                    {breach.severity}
                                                </Badge>
                                            </TableCell>
                                            <TableCell>
                                                <div className="font-medium">
                                                    {breachTypes[breach.violation_type] ?? breach.violation_type}
                                                </div>
                                                <div className="text-muted-foreground text-xs">
                                                    {breach.field_differences?.length ?? 0} field differences
                                                </div>
                                            </TableCell>
                                            <TableCell>
                                                <div className="font-mono text-xs">{breach.stream}</div>
                                                <Link
                                                    href={`/admin/integrity-breaches/detail/${breach.id}`}
                                                    className="text-muted-foreground font-mono text-xs underline-offset-4 hover:underline"
                                                >
                                                    {breach.stream_key}
                                                </Link>
                                            </TableCell>
                                            <TableCell className="font-mono text-xs">
                                                {breach.txid ? `${breach.txid.slice(0, 12)}…` : '—'}
                                            </TableCell>
                                            <TableCell>
                                                <Badge
                                                    variant={
                                                        breach.recovery_status === 'pending' ? 'secondary' : 'outline'
                                                    }
                                                >
                                                    {breach.recovery_status}
                                                </Badge>
                                            </TableCell>
                                            <TableCell>
                                                <div className="flex justify-end gap-2">
                                                    <Button
                                                        variant="ghost"
                                                        size="sm"
                                                        render={
                                                            <Link
                                                                href={`/admin/integrity-breaches/detail/${breach.id}`}
                                                            />
                                                        }
                                                        nativeButton={false}
                                                    >
                                                        Details
                                                    </Button>
                                                    {breach.recovery_status === 'pending' && (
                                                        <AlertDialog>
                                                            <AlertDialogTrigger
                                                                render={
                                                                    <Button
                                                                        variant="outline"
                                                                        size="sm"
                                                                        disabled={repairingBreachId === breach.id}
                                                                    />
                                                                }
                                                                nativeButton={true}
                                                            >
                                                                <Wrench data-icon="inline-start" />
                                                                {repairingBreachId === breach.id
                                                                    ? 'Repairing…'
                                                                    : 'Repair'}
                                                            </AlertDialogTrigger>
                                                            <AlertDialogContent>
                                                                <AlertDialogHeader>
                                                                    <AlertDialogTitle>
                                                                        Repair breach for {breach.stream_key}?
                                                                    </AlertDialogTitle>
                                                                    <AlertDialogDescription>
                                                                        The application will sync procurement data from
                                                                        MultiChain and mark this breach restored only if
                                                                        the integrity check passes.
                                                                    </AlertDialogDescription>
                                                                </AlertDialogHeader>
                                                                <AlertDialogFooter>
                                                                    <AlertDialogCancel>Cancel</AlertDialogCancel>
                                                                    <AlertDialogAction
                                                                        onClick={() => repairBreach(breach.id)}
                                                                    >
                                                                        Repair from blockchain
                                                                    </AlertDialogAction>
                                                                </AlertDialogFooter>
                                                            </AlertDialogContent>
                                                        </AlertDialog>
                                                    )}
                                                </div>
                                            </TableCell>
                                        </TableRow>
                                    ))}
                                </TableBody>
                            </Table>
                        )}
                    </CardContent>
                    {breaches.last_page > 1 && (
                        <div className="flex flex-wrap items-center justify-between gap-3 p-4">
                            <span className="text-muted-foreground text-sm">
                                Page {breaches.current_page} of {breaches.last_page}
                            </span>
                            <Pagination className="mx-0 w-auto">
                                <PaginationContent>
                                    {breaches.links.map((link, index) => {
                                        const label = link.label.includes('Previous')
                                            ? 'Previous'
                                            : link.label.includes('Next')
                                              ? 'Next'
                                              : link.label;
                                        if (label === 'Previous') {
                                            return (
                                                <PaginationItem key={index}>
                                                    <PaginationPrevious href={link.url ?? undefined} />
                                                </PaginationItem>
                                            );
                                        }
                                        if (label === 'Next') {
                                            return (
                                                <PaginationItem key={index}>
                                                    <PaginationNext href={link.url ?? undefined} />
                                                </PaginationItem>
                                            );
                                        }
                                        if (label.includes('...')) {
                                            return (
                                                <PaginationItem key={index}>
                                                    <PaginationEllipsis />
                                                </PaginationItem>
                                            );
                                        }
                                        return (
                                            <PaginationItem key={index}>
                                                <PaginationLink href={link.url ?? undefined} isActive={link.active}>
                                                    {label}
                                                </PaginationLink>
                                            </PaginationItem>
                                        );
                                    })}
                                </PaginationContent>
                            </Pagination>
                        </div>
                    )}
                </Card>
            </div>
        </AppLayout>
    );
}
