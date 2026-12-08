import { HeroCard } from '@/components/hero-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Collapsible, CollapsibleContent } from '@/components/ui/collapsible';
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Progress } from '@/components/ui/progress';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Skeleton } from '@/components/ui/skeleton';
import { Spinner } from '@/components/ui/spinner';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useBlockchainExplorer } from '@/hooks/use-blockchain-explorer';
import {
    formatBlockchainDate,
    formatBytes,
    formatPingTime,
    getSyncStatus,
    truncateHash,
} from '@/lib/blockchain-explorer';
import { cn } from '@/lib/utils';
import AppLayout from '@/layouts/app-layout';
import type { BlockchainExplorerProps } from '@/types';
import { Head, Link, router } from '@inertiajs/react';
import { formatDistanceToNow } from 'date-fns';
import {
    Activity,
    AlertCircle,
    Blocks,
    CheckCircle,
    CheckCircle2,
    ChevronRight,
    CircleAlert,
    Database,
    FileText,
    HeartPulse,
    LayoutDashboard,
    Network,
    RefreshCw,
    Search,
    SearchX,
    Shield,
    ShieldAlert,
    TrendingUp,
    TriangleAlert,
    Users,
    Wallet,
    X,
    XCircle,
} from 'lucide-react';
import React, { useCallback, useEffect, useState } from 'react';

const tabs = [
    { value: 'overview', label: 'Overview', icon: LayoutDashboard },
    { value: 'blocks', label: 'Blocks', icon: Blocks },
    { value: 'streams', label: 'Streams', icon: Database },
    { value: 'addresses', label: 'Addresses', icon: Wallet },
    { value: 'peers', label: 'Peers', icon: Users },
    { value: 'status', label: 'Node Status', icon: HeartPulse },
] as const;

type SearchResultField = readonly [label: string, key: string];

const blockFields: SearchResultField[] = [
    ['Height', 'height'],
    ['Hash', 'hash'],
    ['Confirmations', 'confirmations'],
    ['Size (bytes)', 'size'],
    ['Time', 'time'],
    ['Generator', 'generator'],
    ['Difficulty', 'difficulty'],
    ['Nonce', 'nonce'],
];

const transactionFields: SearchResultField[] = [
    ['Transaction', 'txid'],
    ['Hash', 'hash'],
    ['Confirmations', 'confirmations'],
    ['Size (bytes)', 'size'],
    ['Time', 'time'],
    ['Block', 'blockhash'],
    ['Lock time', 'locktime'],
];

const addressFields: SearchResultField[] = [
    ['Address', 'address'],
    ['Valid', 'isvalid'],
    ['Owned by node', 'ismine'],
    ['Watch only', 'iswatchonly'],
    ['Balance', 'amount'],
    ['Confirmations', 'confirmations'],
];

function formatSearchValue(value: unknown): string {
    if (typeof value === 'boolean') return value ? 'Yes' : 'No';
    if (typeof value === 'number') return value.toLocaleString();
    if (typeof value === 'string') return value;
    if (value && typeof value === 'object') return JSON.stringify(value);
    return '—';
}

const BREACH_TYPE_LABELS: Record<string, string> = {
    hash_mismatch: 'Hash Mismatch',
    content_mismatch: 'Content Mismatch',
    user_address_tampered: 'Address Tampered',
    unauthorized_publisher: 'Unauthorized Publisher',
    row_deleted: 'Row Deleted',
};

export default function BlockchainExplorer({
    snapshot,
    streamNames,
    canViewMirror,
    mirrorStatus,
}: BlockchainExplorerProps) {
    const {
        searchQuery,
        setSearchQuery,
        selectedTab,
        setSelectedTab,
        isRefreshing,
        autoRefresh,
        setAutoRefresh,
        isSearching,
        search,
        clearSearchResults,
        expandedBlocks,
        expandedPeers,
        handleSearch,
        handleRefresh,
        toggleBlockExpansion,
        togglePeerExpansion,
    } = useBlockchainExplorer();
    const { overview, latestBlocks, streams, addresses, peers, health, error, updatedAt } = snapshot;
    const isHealthy = health?.status === 'healthy';
    const [streamFilter, setStreamFilter] = useState('');
    const [mirrorRequestError, setMirrorRequestError] = useState<string | null>(null);
    const [mirrorRefreshing, setMirrorRefreshing] = useState(false);

    const reloadMirror = useCallback(() => {
        const failed = () => {
            setMirrorRequestError('Unable to load mirror status. Please try again.');
            return false;
        };

        router.reload({
            only: ['mirrorStatus'],
            onStart: () => {
                setMirrorRequestError(null);
                setMirrorRefreshing(true);
            },
            onError: failed,
            onHttpException: failed,
            onNetworkError: failed,
            onFinish: () => setMirrorRefreshing(false),
        });
    }, []);

    useEffect(() => {
        if (
            (selectedTab === 'status' || selectedTab === 'streams') &&
            canViewMirror &&
            mirrorStatus === undefined &&
            !mirrorRefreshing &&
            !mirrorRequestError
        ) {
            reloadMirror();
        }
    }, [selectedTab, canViewMirror, mirrorStatus, mirrorRefreshing, mirrorRequestError, reloadMirror]);

    const mirrorFeedback =
        mirrorRequestError || mirrorStatus === null ? (
            <Empty>
                <EmptyHeader>
                    <EmptyMedia variant="icon">
                        <CircleAlert />
                    </EmptyMedia>
                    <EmptyTitle>Mirror Status Unavailable</EmptyTitle>
                    <EmptyDescription>
                        {mirrorRequestError ?? 'Unable to load mirror status. Please try again.'}
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <Button onClick={reloadMirror} disabled={mirrorRefreshing} variant="outline">
                        <RefreshCw data-icon="inline-start" />
                        Retry
                    </Button>
                </EmptyContent>
            </Empty>
        ) : (
            <div role="status" aria-label="Loading mirror status" className="flex flex-col gap-4">
                <Skeleton className="h-24 w-full" />
                <Skeleton className="h-48 w-full" />
            </div>
        );

    const noRecentBlocks = (
        <Empty>
            <EmptyHeader>
                <EmptyMedia variant="icon">
                    <Blocks />
                </EmptyMedia>
                <EmptyTitle>No Recent Blocks Available</EmptyTitle>
                <EmptyDescription>No recent blocks were returned. Refresh to try again.</EmptyDescription>
            </EmptyHeader>
        </Empty>
    );

    const selectedTabLabel = tabs.find((tab) => tab.value === selectedTab)?.label ?? 'Select a tab';
    const searchResults = search?.results;
    const streamQuery = streamFilter.trim().toLowerCase();
    const matchesStream = (id: string, name?: string) =>
        id.toLowerCase().includes(streamQuery) || name?.toLowerCase().includes(streamQuery);
    const visibleStreams = streams.filter(({ name }) => matchesStream(name, streamNames[name]));
    const visibleMirrorStreams = Object.entries(mirrorStatus?.stream_counts ?? {})
        .filter(([id]) => matchesStream(id, mirrorStatus?.stream_names[id]))
        .sort(([, a], [, b]) => b - a);
    const breachRatio =
        mirrorStatus && mirrorStatus.total_records > 0
            ? (mirrorStatus.unresolved_breaches / mirrorStatus.total_records) * 100
            : 0;
    const healthPercentage = Math.max(0, 100 - breachRatio);
    const { icon: IntegrityIcon, message: integrityMessage } =
        healthPercentage >= 100
            ? { icon: CheckCircle2, message: 'No unresolved breaches recorded' }
            : healthPercentage >= 95
              ? { icon: TriangleAlert, message: 'Minor breaches detected — review recommended' }
              : { icon: CircleAlert, message: 'Significant breaches detected — immediate action required' };

    return (
        <AppLayout
            breadcrumbs={[
                { title: 'Admin', href: '/admin/dashboard' },
                { title: 'Blockchain Explorer', href: '/admin/blockchain-explorer' },
            ]}
        >
            <Head title="Blockchain Explorer" />
            <div className="from-background to-muted/20 flex h-full flex-1 flex-col gap-4 rounded-xl bg-linear-to-b p-4 sm:gap-6 sm:p-6">
                {error && (
                    <Card className="border-destructive">
                        <CardHeader>
                            <CardTitle className="text-destructive">Blockchain Data Unavailable</CardTitle>
                            <CardDescription>{error}</CardDescription>
                        </CardHeader>
                    </Card>
                )}
                {overview && (
                    <Card className="bg-primary/100/5 border-emerald-500/20">
                        <CardContent className="py-3">
                            <div className="flex flex-col gap-3 sm:flex-row sm:items-center">
                                <div className="flex items-center gap-3">
                                    <div className="relative">
                                        <div className="bg-primary/100 h-3 w-3 rounded-full" />
                                        <div className="bg-primary/100 absolute inset-0 h-3 w-3 animate-ping rounded-full opacity-75" />
                                    </div>
                                    <div>
                                        <p className="text-sm font-medium">RPC Node: Reachable</p>
                                        <p className="text-muted-foreground text-xs">
                                            {overview.connections} peer connections • {overview.nodes} configured{' '}
                                            {overview.nodes === 1 ? 'node' : 'nodes'} • Last updated{' '}
                                            {updatedAt
                                                ? formatDistanceToNow(new Date(updatedAt), { addSuffix: true })
                                                : 'N/A'}
                                        </p>
                                    </div>
                                </div>
                                {autoRefresh && (
                                    <Badge variant="secondary" className="self-start sm:self-auto">
                                        Auto-refresh enabled
                                    </Badge>
                                )}
                            </div>
                        </CardContent>
                    </Card>
                )}
                <HeroCard
                    icon={Blocks}
                    title="Blockchain Explorer"
                    description="Browse blocks, transactions, streams, addresses and network peers."
                    actions={
                        <div className="flex flex-col gap-2 sm:flex-row">
                            <Button onClick={handleRefresh} variant="outline" disabled={isRefreshing}>
                                {isRefreshing ? (
                                    <Spinner data-icon="inline-start" />
                                ) : (
                                    <RefreshCw data-icon="inline-start" />
                                )}
                                {isRefreshing ? 'Refreshing…' : error ? 'Retry Connection' : 'Refresh'}
                            </Button>
                            <Button
                                onClick={() => setAutoRefresh(!autoRefresh)}
                                variant={autoRefresh ? 'default' : 'outline'}
                            >
                                {autoRefresh ? 'Auto-refresh On' : 'Enable Auto-refresh'}
                            </Button>
                        </div>
                    }
                />
                <Card>
                    <CardContent>
                        <div className="flex flex-col gap-3 sm:flex-row">
                            <div className="relative flex-1">
                                <Search className="text-muted-foreground absolute top-1/2 left-3 -translate-y-1/2" />
                                <Input
                                    aria-label="Search blocks, transactions, and addresses"
                                    placeholder="Search blocks, transactions, addresses..."
                                    value={searchQuery}
                                    onChange={(event) => setSearchQuery(event.target.value)}
                                    onKeyDown={(event) => event.key === 'Enter' && handleSearch()}
                                    className="pl-10"
                                    disabled={isSearching}
                                />
                            </div>
                            <Button onClick={handleSearch} disabled={isSearching} className="sm:w-auto">
                                {isSearching ? (
                                    <>
                                        <Spinner data-icon="inline-start" />
                                        Searching...
                                    </>
                                ) : (
                                    <>
                                        <Search data-icon="inline-start" />
                                        Search
                                    </>
                                )}
                            </Button>
                        </div>
                    </CardContent>
                </Card>
                {search && searchResults && (
                    <Card>
                        <CardHeader className="flex flex-row items-start justify-between gap-2">
                            <div className="flex flex-col gap-1">
                                <CardTitle>Search Results</CardTitle>
                                <CardDescription>Matches for "{search.query}"</CardDescription>
                            </div>
                            <Button variant="ghost" size="sm" onClick={clearSearchResults}>
                                <X data-icon="inline-start" />
                                Clear
                            </Button>
                        </CardHeader>
                        <CardContent>
                            {searchResults.block || searchResults.transaction || searchResults.address ? (
                                <div className="grid gap-4 lg:grid-cols-3">
                                    {[
                                        { title: 'Block', data: searchResults.block, fields: blockFields },
                                        {
                                            title: 'Transaction',
                                            data: searchResults.transaction,
                                            fields: transactionFields,
                                        },
                                        {
                                            title: 'Address',
                                            data: searchResults.address,
                                            fields: addressFields,
                                        },
                                    ].map(({ title, data, fields }) => {
                                        if (!data) return null;
                                        return (
                                            <Card key={title}>
                                                <CardHeader>
                                                    <CardTitle>{title}</CardTitle>
                                                </CardHeader>
                                                <CardContent>
                                                    <dl className="flex flex-col gap-2 text-sm">
                                                        {fields
                                                            .filter(([, key]) => data[key] != null)
                                                            .map(([label, key]) => (
                                                                <div
                                                                    key={key}
                                                                    className="flex items-baseline justify-between gap-4"
                                                                >
                                                                    <dt className="text-muted-foreground font-medium">
                                                                        {label}
                                                                    </dt>
                                                                    <dd className="text-right font-mono text-xs break-all">
                                                                        {formatSearchValue(data[key])}
                                                                    </dd>
                                                                </div>
                                                            ))}
                                                    </dl>
                                                    <details className="mt-4">
                                                        <summary className="text-muted-foreground cursor-pointer text-xs">
                                                            Raw response
                                                        </summary>
                                                        <pre className="mt-2 max-h-64 overflow-auto text-xs whitespace-pre-wrap">
                                                            {JSON.stringify(data, null, 2)}
                                                        </pre>
                                                    </details>
                                                </CardContent>
                                            </Card>
                                        );
                                    })}
                                </div>
                            ) : (
                                <Empty>
                                    <EmptyHeader>
                                        <EmptyMedia variant="icon">
                                            <SearchX />
                                        </EmptyMedia>
                                        <EmptyTitle>No Results Found</EmptyTitle>
                                        <EmptyDescription>
                                            No block, transaction or address matches "{search.query}".
                                        </EmptyDescription>
                                    </EmptyHeader>
                                </Empty>
                            )}
                        </CardContent>
                    </Card>
                )}
                {overview && (
                    <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-4">
                        <Card>
                            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
                                <CardTitle className="text-sm font-medium">Chain Height</CardTitle>
                                <TrendingUp className="text-muted-foreground" />
                            </CardHeader>
                            <CardContent>
                                {isRefreshing ? (
                                    <>
                                        <Skeleton className="mb-2 h-8 w-24" />
                                        <Skeleton className="h-3 w-32" />
                                    </>
                                ) : (
                                    <>
                                        <div className="text-xl font-bold sm:text-2xl">
                                            {overview.blocks.toLocaleString()}
                                        </div>
                                        <p className="text-muted-foreground mt-1 text-xs">
                                            {overview.chain} | {overview.protocol}
                                        </p>
                                    </>
                                )}
                            </CardContent>
                        </Card>

                        <Card>
                            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
                                <CardTitle className="text-sm font-medium">Connections</CardTitle>
                                <Network className="text-muted-foreground" />
                            </CardHeader>
                            <CardContent>
                                {isRefreshing ? (
                                    <>
                                        <Skeleton className="mb-2 h-8 w-16" />
                                        <Skeleton className="h-3 w-24" />
                                    </>
                                ) : (
                                    <>
                                        <div className="text-xl font-bold sm:text-2xl">{overview.connections}</div>
                                        <p className="text-muted-foreground mt-1 text-xs">Active peers</p>
                                    </>
                                )}
                            </CardContent>
                        </Card>

                        <Card>
                            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
                                <CardTitle className="text-sm font-medium">Streams</CardTitle>
                                <Database className="text-muted-foreground" />
                            </CardHeader>
                            <CardContent>
                                {isRefreshing ? (
                                    <>
                                        <Skeleton className="mb-2 h-8 w-16" />
                                        <Skeleton className="h-3 w-28" />
                                    </>
                                ) : (
                                    <>
                                        <div className="text-xl font-bold sm:text-2xl">{streams.length}</div>
                                        <p className="text-muted-foreground mt-1 text-xs">
                                            {streams.filter((stream) => stream.subscribed).length} subscribed
                                        </p>
                                    </>
                                )}
                            </CardContent>
                        </Card>

                        <Card>
                            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
                                <CardTitle className="text-sm font-medium">Wallet Addresses</CardTitle>
                                <Wallet className="text-muted-foreground" />
                            </CardHeader>
                            <CardContent>
                                {isRefreshing ? (
                                    <>
                                        <Skeleton className="mb-2 h-8 w-16" />
                                        <Skeleton className="h-3 w-28" />
                                    </>
                                ) : (
                                    <>
                                        <div className="text-xl font-bold sm:text-2xl">{addresses.length}</div>
                                        <p className="text-muted-foreground mt-1 text-xs">
                                            {addresses.filter((address) => address.ismine).length} owned by node
                                        </p>
                                    </>
                                )}
                            </CardContent>
                        </Card>
                    </div>
                )}
                <Tabs value={selectedTab} onValueChange={setSelectedTab} className="flex-1 flex-col gap-4">
                    <div className="lg:hidden">
                        <Select value={selectedTab} onValueChange={(value) => value && setSelectedTab(value)}>
                            <SelectTrigger className="w-full" aria-label="Explorer section">
                                <SelectValue placeholder="Select a tab">{() => selectedTabLabel}</SelectValue>
                            </SelectTrigger>
                            <SelectContent>
                                <SelectGroup>
                                    {tabs.map((tab) => (
                                        <SelectItem key={tab.value} value={tab.value}>
                                            {tab.label}
                                        </SelectItem>
                                    ))}
                                </SelectGroup>
                            </SelectContent>
                        </Select>
                    </div>
                    <TabsList variant="line" className="hidden lg:flex" aria-label="Explorer sections">
                        {tabs.map((tab) => (
                            <TabsTrigger key={tab.value} value={tab.value}>
                                <tab.icon data-icon="inline-start" />
                                {tab.label}
                            </TabsTrigger>
                        ))}
                    </TabsList>
                    <div className="rounded-lg border p-4 sm:p-6">
                        {overview ? (
                            <>
                                {/* Overview Tab */}
                                <TabsContent value="overview">
                                    <div className="grid gap-6 md:grid-cols-2">
                                        <Card>
                                            <CardHeader>
                                                <CardTitle>Chain Summary</CardTitle>
                                                <CardDescription>
                                                    Current blockchain state and parameters
                                                </CardDescription>
                                            </CardHeader>
                                            <CardContent>
                                                <dl className="flex flex-col gap-3 text-sm">
                                                    <div className="flex justify-between gap-4 sm:grid sm:grid-cols-[140px_1fr]">
                                                        <dt className="text-muted-foreground font-medium">
                                                            Chain Name
                                                        </dt>
                                                        <dd className="text-right sm:text-left">{overview.chain}</dd>
                                                    </div>
                                                    <div className="flex justify-between gap-4 sm:grid sm:grid-cols-[140px_1fr]">
                                                        <dt className="text-muted-foreground font-medium">
                                                            Protocol Version
                                                        </dt>
                                                        <dd className="text-right sm:text-left">{overview.protocol}</dd>
                                                    </div>
                                                    <div className="flex justify-between gap-4 sm:grid sm:grid-cols-[140px_1fr]">
                                                        <dt className="text-muted-foreground font-medium">Blocks</dt>
                                                        <dd className="text-right font-mono sm:text-left">
                                                            {overview.blocks.toLocaleString()}
                                                        </dd>
                                                    </div>
                                                    <div className="flex justify-between gap-4 sm:grid sm:grid-cols-[140px_1fr]">
                                                        <dt className="text-muted-foreground font-medium">
                                                            Difficulty
                                                        </dt>
                                                        <dd className="text-right font-mono sm:text-left">
                                                            {overview.difficulty.toFixed(8)}
                                                        </dd>
                                                    </div>
                                                    <div className="flex justify-between gap-4 sm:grid sm:grid-cols-[140px_1fr]">
                                                        <dt className="text-muted-foreground font-medium">
                                                            Connections
                                                        </dt>
                                                        <dd className="text-right sm:text-left">
                                                            {overview.connections}
                                                        </dd>
                                                    </div>
                                                    <div className="flex justify-between gap-4 sm:grid sm:grid-cols-[140px_1fr]">
                                                        <dt className="text-muted-foreground font-medium">Streams</dt>
                                                        <dd className="text-right sm:text-left">{streams.length}</dd>
                                                    </div>
                                                    <div className="flex justify-between gap-4 sm:grid sm:grid-cols-[140px_1fr]">
                                                        <dt className="text-muted-foreground font-medium">Addresses</dt>
                                                        <dd className="text-right sm:text-left">{addresses.length}</dd>
                                                    </div>
                                                </dl>
                                            </CardContent>
                                        </Card>

                                        <Card>
                                            <CardHeader>
                                                <CardTitle>Node Information</CardTitle>
                                                <CardDescription>Local node details and configuration</CardDescription>
                                            </CardHeader>
                                            <CardContent>
                                                <dl className="flex flex-col gap-3 text-sm">
                                                    <div className="flex justify-between gap-4 sm:grid sm:grid-cols-[140px_1fr]">
                                                        <dt className="text-muted-foreground font-medium">Version</dt>
                                                        <dd className="text-right sm:text-left">{overview.version}</dd>
                                                    </div>
                                                    <div className="flex flex-col gap-2 sm:grid sm:grid-cols-[140px_1fr] sm:gap-4">
                                                        <dt className="text-muted-foreground font-medium">
                                                            Node Address
                                                        </dt>
                                                        <dd className="font-mono text-xs break-all">
                                                            {overview.nodeaddress}
                                                        </dd>
                                                    </div>
                                                </dl>
                                            </CardContent>
                                        </Card>

                                        <Card className="md:col-span-2">
                                            <CardHeader>
                                                <CardTitle>Recent Blocks</CardTitle>
                                                <CardDescription>Latest blocks added to the blockchain</CardDescription>
                                            </CardHeader>
                                            <CardContent>
                                                {latestBlocks.length === 0 ? (
                                                    noRecentBlocks
                                                ) : (
                                                    <>
                                                        <div className="flex flex-col gap-3 md:hidden">
                                                            {latestBlocks.slice(0, 10).map((block) => (
                                                                <Card key={block.hash} className="p-3">
                                                                    <div className="flex flex-col gap-2">
                                                                        <div className="flex items-center justify-between gap-2">
                                                                            <Badge
                                                                                variant="outline"
                                                                                className="text-xs"
                                                                            >
                                                                                #{block.height}
                                                                            </Badge>
                                                                            <span className="text-muted-foreground text-xs">
                                                                                {formatDistanceToNow(
                                                                                    new Date(block.time * 1000),
                                                                                    {
                                                                                        addSuffix: true,
                                                                                    },
                                                                                )}
                                                                            </span>
                                                                        </div>
                                                                        <div className="flex flex-col gap-1">
                                                                            <div className="text-muted-foreground text-xs">
                                                                                Hash
                                                                            </div>
                                                                            <div className="font-mono text-xs break-all">
                                                                                {truncateHash(block.hash, 20)}
                                                                            </div>
                                                                        </div>
                                                                        <div className="grid grid-cols-2 gap-3 text-sm">
                                                                            <div>
                                                                                <div className="text-muted-foreground text-xs">
                                                                                    Transactions
                                                                                </div>
                                                                                <div className="font-medium">
                                                                                    {block.tx_count}
                                                                                </div>
                                                                            </div>
                                                                            <div>
                                                                                <div className="text-muted-foreground text-xs">
                                                                                    Size
                                                                                </div>
                                                                                <div className="font-medium">
                                                                                    {formatBytes(block.size)}
                                                                                </div>
                                                                            </div>
                                                                        </div>
                                                                    </div>
                                                                </Card>
                                                            ))}
                                                        </div>
                                                        <div className="hidden overflow-x-auto md:block">
                                                            <Table>
                                                                <TableHeader>
                                                                    <TableRow>
                                                                        <TableHead>Height</TableHead>
                                                                        <TableHead>Hash</TableHead>
                                                                        <TableHead>Miner</TableHead>
                                                                        <TableHead className="text-right">
                                                                            Transactions
                                                                        </TableHead>
                                                                        <TableHead className="text-right">
                                                                            Size
                                                                        </TableHead>
                                                                        <TableHead>Time</TableHead>
                                                                    </TableRow>
                                                                </TableHeader>
                                                                <TableBody>
                                                                    {latestBlocks.slice(0, 10).map((block) => (
                                                                        <TableRow
                                                                            key={block.hash}
                                                                            className="hover:bg-accent"
                                                                        >
                                                                            <TableCell className="font-medium">
                                                                                {block.height}
                                                                            </TableCell>
                                                                            <TableCell className="font-mono text-xs">
                                                                                {truncateHash(block.hash, 16)}
                                                                            </TableCell>
                                                                            <TableCell className="font-mono text-xs">
                                                                                {truncateHash(block.miner, 16)}
                                                                            </TableCell>
                                                                            <TableCell className="text-right">
                                                                                {block.tx_count}
                                                                            </TableCell>
                                                                            <TableCell className="text-right">
                                                                                {formatBytes(block.size)}
                                                                            </TableCell>
                                                                            <TableCell className="text-muted-foreground text-xs">
                                                                                {formatBlockchainDate(block.time)}
                                                                            </TableCell>
                                                                        </TableRow>
                                                                    ))}
                                                                </TableBody>
                                                            </Table>
                                                        </div>
                                                    </>
                                                )}
                                            </CardContent>
                                        </Card>
                                    </div>
                                </TabsContent>

                                {/* Blocks Tab */}
                                <TabsContent value="blocks">
                                    <Card>
                                        <CardHeader>
                                            <CardTitle>Recent Blocks</CardTitle>
                                            <CardDescription>Latest blocks mined on the blockchain</CardDescription>
                                        </CardHeader>
                                        <CardContent>
                                            {latestBlocks.length === 0 ? (
                                                noRecentBlocks
                                            ) : (
                                                <>
                                                    <div className="flex flex-col gap-3 md:hidden">
                                                        {latestBlocks.map((block) => (
                                                            <Card key={block.hash} className="p-4">
                                                                <button
                                                                    onClick={() => toggleBlockExpansion(block.hash)}
                                                                    className="w-full touch-manipulation"
                                                                >
                                                                    <div className="flex items-start justify-between gap-3">
                                                                        <div className="flex flex-1 flex-col gap-2 text-left">
                                                                            <div className="flex items-center gap-2">
                                                                                <Badge variant="outline">
                                                                                    #{block.height}
                                                                                </Badge>
                                                                                <span className="text-muted-foreground text-xs">
                                                                                    {formatDistanceToNow(
                                                                                        new Date(block.time * 1000),
                                                                                        {
                                                                                            addSuffix: true,
                                                                                        },
                                                                                    )}
                                                                                </span>
                                                                            </div>
                                                                            <div className="flex flex-col gap-1">
                                                                                <div className="text-muted-foreground text-xs">
                                                                                    Hash
                                                                                </div>
                                                                                <div className="font-mono text-xs break-all">
                                                                                    {truncateHash(block.hash, 20)}
                                                                                </div>
                                                                            </div>
                                                                            <div className="flex gap-4 text-sm">
                                                                                <div>
                                                                                    <span className="text-muted-foreground">
                                                                                        Txs:{' '}
                                                                                    </span>
                                                                                    <span className="font-medium">
                                                                                        {block.tx_count}
                                                                                    </span>
                                                                                </div>
                                                                                <div>
                                                                                    <span className="text-muted-foreground">
                                                                                        Size:{' '}
                                                                                    </span>
                                                                                    <span className="font-medium">
                                                                                        {formatBytes(block.size)}
                                                                                    </span>
                                                                                </div>
                                                                            </div>
                                                                        </div>
                                                                        <ChevronRight
                                                                            className={cn(
                                                                                'text-muted-foreground h-5 w-5 shrink-0 transition-transform',
                                                                                expandedBlocks.has(block.hash) &&
                                                                                    'rotate-90',
                                                                            )}
                                                                        />
                                                                    </div>
                                                                </button>
                                                                {expandedBlocks.has(block.hash) && (
                                                                    <div className="mt-3 flex flex-col gap-3 border-t pt-3">
                                                                        <div>
                                                                            <div className="text-muted-foreground text-xs">
                                                                                Full Hash
                                                                            </div>
                                                                            <div className="mt-1 font-mono text-xs break-all">
                                                                                {block.hash}
                                                                            </div>
                                                                        </div>
                                                                        <div>
                                                                            <div className="text-muted-foreground text-xs">
                                                                                Miner Address
                                                                            </div>
                                                                            <div className="mt-1 font-mono text-xs break-all">
                                                                                {block.miner}
                                                                            </div>
                                                                        </div>
                                                                        <div>
                                                                            <div className="text-muted-foreground text-xs">
                                                                                Time
                                                                            </div>
                                                                            <div className="mt-1 text-sm">
                                                                                {formatBlockchainDate(block.time)}
                                                                            </div>
                                                                        </div>
                                                                    </div>
                                                                )}
                                                            </Card>
                                                        ))}
                                                    </div>
                                                    <div className="hidden overflow-x-auto md:block">
                                                        <Table>
                                                            <TableHeader>
                                                                <TableRow>
                                                                    <TableHead className="w-12"></TableHead>
                                                                    <TableHead>Height</TableHead>
                                                                    <TableHead>Hash</TableHead>
                                                                    <TableHead>Miner</TableHead>
                                                                    <TableHead>Transactions</TableHead>
                                                                    <TableHead>Size</TableHead>
                                                                    <TableHead>Time</TableHead>
                                                                </TableRow>
                                                            </TableHeader>
                                                            <TableBody>
                                                                {latestBlocks.map((block) => (
                                                                    <React.Fragment key={block.hash}>
                                                                        <TableRow
                                                                            className="hover:bg-muted/50 cursor-pointer"
                                                                            onClick={() =>
                                                                                toggleBlockExpansion(block.hash)
                                                                            }
                                                                        >
                                                                            <TableCell>
                                                                                <ChevronRight
                                                                                    className={cn(
                                                                                        'text-muted-foreground h-4 w-4 transition-transform',
                                                                                        expandedBlocks.has(
                                                                                            block.hash,
                                                                                        ) && 'rotate-90',
                                                                                    )}
                                                                                />
                                                                            </TableCell>
                                                                            <TableCell className="font-medium">
                                                                                {block.height}
                                                                            </TableCell>
                                                                            <TableCell className="font-mono text-xs">
                                                                                {truncateHash(block.hash, 16)}
                                                                            </TableCell>
                                                                            <TableCell className="font-mono text-xs">
                                                                                {truncateHash(block.miner, 16)}
                                                                            </TableCell>
                                                                            <TableCell>{block.tx_count}</TableCell>
                                                                            <TableCell>
                                                                                {formatBytes(block.size)}
                                                                            </TableCell>
                                                                            <TableCell className="text-muted-foreground text-xs">
                                                                                <div className="flex flex-col gap-1">
                                                                                    <span>
                                                                                        {formatBlockchainDate(
                                                                                            block.time,
                                                                                        )}
                                                                                    </span>
                                                                                    <span className="text-muted-foreground text-xs">
                                                                                        (
                                                                                        {formatDistanceToNow(
                                                                                            new Date(block.time * 1000),
                                                                                            { addSuffix: true },
                                                                                        )}
                                                                                        )
                                                                                    </span>
                                                                                </div>
                                                                            </TableCell>
                                                                        </TableRow>
                                                                        {expandedBlocks.has(block.hash) && (
                                                                            <TableRow>
                                                                                <TableCell
                                                                                    colSpan={7}
                                                                                    className="bg-muted/20"
                                                                                >
                                                                                    <Collapsible open>
                                                                                        <CollapsibleContent className="px-4 py-3">
                                                                                            <div className="flex flex-col gap-2">
                                                                                                <p className="text-sm font-medium">
                                                                                                    Block Details
                                                                                                </p>
                                                                                                <div className="grid gap-2 text-sm">
                                                                                                    <div className="flex gap-2">
                                                                                                        <span className="text-muted-foreground font-medium">
                                                                                                            Full Hash:
                                                                                                        </span>
                                                                                                        <span className="font-mono break-all">
                                                                                                            {block.hash}
                                                                                                        </span>
                                                                                                    </div>
                                                                                                    <div className="flex gap-2">
                                                                                                        <span className="text-muted-foreground font-medium">
                                                                                                            Miner
                                                                                                            Address:
                                                                                                        </span>
                                                                                                        <span className="font-mono break-all">
                                                                                                            {
                                                                                                                block.miner
                                                                                                            }
                                                                                                        </span>
                                                                                                    </div>
                                                                                                    <div className="flex gap-2">
                                                                                                        <span className="text-muted-foreground font-medium">
                                                                                                            Block Size:
                                                                                                        </span>
                                                                                                        <span>
                                                                                                            {formatBytes(
                                                                                                                block.size,
                                                                                                            )}
                                                                                                        </span>
                                                                                                    </div>
                                                                                                    <div className="flex gap-2">
                                                                                                        <span className="text-muted-foreground font-medium">
                                                                                                            Transaction
                                                                                                            Count:
                                                                                                        </span>
                                                                                                        <span>
                                                                                                            {
                                                                                                                block.tx_count
                                                                                                            }{' '}
                                                                                                            transactions
                                                                                                        </span>
                                                                                                    </div>
                                                                                                </div>
                                                                                            </div>
                                                                                        </CollapsibleContent>
                                                                                    </Collapsible>
                                                                                </TableCell>
                                                                            </TableRow>
                                                                        )}
                                                                    </React.Fragment>
                                                                ))}
                                                            </TableBody>
                                                        </Table>
                                                    </div>
                                                </>
                                            )}
                                        </CardContent>
                                    </Card>
                                </TabsContent>

                                {/* Addresses Tab */}
                                <TabsContent value="addresses">
                                    <Card>
                                        <CardHeader>
                                            <CardTitle>Wallet Addresses</CardTitle>
                                            <CardDescription>Blockchain addresses managed by this node</CardDescription>
                                        </CardHeader>
                                        <CardContent>
                                            {addresses.length === 0 ? (
                                                <Empty>
                                                    <EmptyHeader>
                                                        <EmptyMedia variant="icon">
                                                            <Wallet />
                                                        </EmptyMedia>
                                                        <EmptyTitle>No Wallet Addresses</EmptyTitle>
                                                        <EmptyDescription>
                                                            There are no wallet addresses configured for this node.
                                                        </EmptyDescription>
                                                    </EmptyHeader>
                                                </Empty>
                                            ) : (
                                                <>
                                                    <div className="flex flex-col gap-3 md:hidden">
                                                        {addresses.map((address) => (
                                                            <Card key={address.address} className="p-4">
                                                                <div className="flex flex-col gap-2">
                                                                    <div className="flex items-start justify-between gap-2">
                                                                        <div className="text-muted-foreground text-xs">
                                                                            Address
                                                                        </div>
                                                                        {address.ismine && (
                                                                            <Badge
                                                                                variant="default"
                                                                                className="text-xs"
                                                                            >
                                                                                Mine
                                                                            </Badge>
                                                                        )}
                                                                    </div>
                                                                    <div className="font-mono text-sm break-all">
                                                                        {address.address}
                                                                    </div>
                                                                </div>
                                                            </Card>
                                                        ))}
                                                    </div>
                                                    <div className="hidden overflow-x-auto md:block">
                                                        <Table>
                                                            <TableHeader>
                                                                <TableRow>
                                                                    <TableHead>Address</TableHead>
                                                                    <TableHead>Status</TableHead>
                                                                </TableRow>
                                                            </TableHeader>
                                                            <TableBody>
                                                                {addresses.map((address) => (
                                                                    <TableRow key={address.address}>
                                                                        <TableCell className="font-mono text-sm">
                                                                            {address.address}
                                                                        </TableCell>
                                                                        <TableCell>
                                                                            {address.ismine && (
                                                                                <Badge variant="default">Mine</Badge>
                                                                            )}
                                                                        </TableCell>
                                                                    </TableRow>
                                                                ))}
                                                            </TableBody>
                                                        </Table>
                                                    </div>
                                                </>
                                            )}
                                        </CardContent>
                                    </Card>
                                </TabsContent>

                                {/* Peers Tab */}
                                <TabsContent value="peers">
                                    <Card>
                                        <CardHeader>
                                            <CardTitle>Network Peers</CardTitle>
                                            <CardDescription>
                                                Connected nodes in the network with detailed connection metrics
                                            </CardDescription>
                                        </CardHeader>
                                        <CardContent>
                                            {peers.length > 0 ? (
                                                <>
                                                    <div className="flex flex-col gap-3 md:hidden">
                                                        {peers.map((peer) => (
                                                            <Card key={peer.id} className="p-4">
                                                                <button
                                                                    onClick={() => togglePeerExpansion(peer.id)}
                                                                    className="w-full touch-manipulation"
                                                                >
                                                                    <div className="flex items-start justify-between gap-3">
                                                                        <div className="flex flex-1 flex-col gap-2 text-left">
                                                                            <div className="font-mono text-sm break-all">
                                                                                {peer.addr}
                                                                            </div>
                                                                            <div className="flex flex-wrap gap-2">
                                                                                <Badge
                                                                                    variant={
                                                                                        peer.inbound
                                                                                            ? 'secondary'
                                                                                            : 'default'
                                                                                    }
                                                                                    className="text-xs"
                                                                                >
                                                                                    {peer.inbound
                                                                                        ? 'Inbound'
                                                                                        : 'Outbound'}
                                                                                </Badge>
                                                                                <Badge
                                                                                    variant={
                                                                                        peer.synced_blocks >=
                                                                                        (peer.startingheight || 0)
                                                                                            ? 'default'
                                                                                            : 'secondary'
                                                                                    }
                                                                                    className="text-xs"
                                                                                >
                                                                                    {getSyncStatus(
                                                                                        peer.synced_blocks || 0,
                                                                                        peer.startingheight || 0,
                                                                                    )}
                                                                                </Badge>
                                                                            </div>
                                                                            <div className="text-muted-foreground flex gap-4 text-xs">
                                                                                <span>
                                                                                    Ping:{' '}
                                                                                    {formatPingTime(peer.pingtime)}
                                                                                </span>
                                                                                <span>Score: {peer.banscore || 0}</span>
                                                                            </div>
                                                                        </div>
                                                                        <ChevronRight
                                                                            className={cn(
                                                                                'text-muted-foreground h-5 w-5 shrink-0 transition-transform',
                                                                                expandedPeers.has(peer.id) &&
                                                                                    'rotate-90',
                                                                            )}
                                                                        />
                                                                    </div>
                                                                </button>
                                                                {expandedPeers.has(peer.id) && (
                                                                    <div className="mt-3 flex flex-col gap-3 border-t pt-3">
                                                                        <div className="grid grid-cols-2 gap-3 text-sm">
                                                                            <div>
                                                                                <div className="text-muted-foreground text-xs">
                                                                                    Version
                                                                                </div>
                                                                                <div className="mt-1">
                                                                                    {peer.subver}
                                                                                </div>
                                                                            </div>
                                                                            <div>
                                                                                <div className="text-muted-foreground text-xs">
                                                                                    Time Offset
                                                                                </div>
                                                                                <div className="mt-1">
                                                                                    {peer.timeoffset || 0}s
                                                                                </div>
                                                                            </div>
                                                                            <div>
                                                                                <div className="text-muted-foreground text-xs">
                                                                                    Data Sent
                                                                                </div>
                                                                                <div className="mt-1">
                                                                                    {formatBytes(peer.bytessent || 0)}
                                                                                </div>
                                                                            </div>
                                                                            <div>
                                                                                <div className="text-muted-foreground text-xs">
                                                                                    Data Received
                                                                                </div>
                                                                                <div className="mt-1">
                                                                                    {formatBytes(peer.bytesrecv || 0)}
                                                                                </div>
                                                                            </div>
                                                                            <div>
                                                                                <div className="text-muted-foreground text-xs">
                                                                                    Connected
                                                                                </div>
                                                                                <div className="mt-1">
                                                                                    {peer.conntime
                                                                                        ? formatDistanceToNow(
                                                                                              new Date(
                                                                                                  peer.conntime * 1000,
                                                                                              ),
                                                                                              { addSuffix: true },
                                                                                          )
                                                                                        : 'Unknown'}
                                                                                </div>
                                                                            </div>
                                                                            <div>
                                                                                <div className="text-muted-foreground text-xs">
                                                                                    Starting Height
                                                                                </div>
                                                                                <div className="mt-1">
                                                                                    {(
                                                                                        peer.startingheight || 0
                                                                                    ).toLocaleString()}
                                                                                </div>
                                                                            </div>
                                                                        </div>
                                                                    </div>
                                                                )}
                                                            </Card>
                                                        ))}
                                                    </div>
                                                    <div className="hidden overflow-x-auto md:block">
                                                        <Table>
                                                            <TableHeader>
                                                                <TableRow>
                                                                    <TableHead className="w-12"></TableHead>
                                                                    <TableHead>Address</TableHead>
                                                                    <TableHead>Version</TableHead>
                                                                    <TableHead>Direction</TableHead>
                                                                    <TableHead>Ping</TableHead>
                                                                    <TableHead>Sync Status</TableHead>
                                                                    <TableHead>Ban Score</TableHead>
                                                                    <TableHead>Connected</TableHead>
                                                                </TableRow>
                                                            </TableHeader>
                                                            <TableBody>
                                                                {peers.map((peer) => (
                                                                    <React.Fragment key={peer.id}>
                                                                        <TableRow
                                                                            className="hover:bg-muted/50 cursor-pointer"
                                                                            onClick={() => togglePeerExpansion(peer.id)}
                                                                        >
                                                                            <TableCell>
                                                                                <ChevronRight
                                                                                    className={cn(
                                                                                        'text-muted-foreground h-4 w-4 transition-transform',
                                                                                        expandedPeers.has(peer.id) &&
                                                                                            'rotate-90',
                                                                                    )}
                                                                                />
                                                                            </TableCell>
                                                                            <TableCell className="font-mono text-sm">
                                                                                {peer.addr}
                                                                            </TableCell>
                                                                            <TableCell>{peer.subver}</TableCell>
                                                                            <TableCell>
                                                                                <Badge
                                                                                    variant={
                                                                                        peer.inbound
                                                                                            ? 'secondary'
                                                                                            : 'default'
                                                                                    }
                                                                                >
                                                                                    {peer.inbound
                                                                                        ? 'Inbound'
                                                                                        : 'Outbound'}
                                                                                </Badge>
                                                                            </TableCell>
                                                                            <TableCell className="font-mono text-sm">
                                                                                {formatPingTime(peer.pingtime)}
                                                                            </TableCell>
                                                                            <TableCell>
                                                                                <Badge
                                                                                    variant={
                                                                                        peer.synced_blocks >=
                                                                                        (peer.startingheight || 0)
                                                                                            ? 'default'
                                                                                            : 'secondary'
                                                                                    }
                                                                                >
                                                                                    {getSyncStatus(
                                                                                        peer.synced_blocks || 0,
                                                                                        peer.startingheight || 0,
                                                                                    )}
                                                                                </Badge>
                                                                            </TableCell>
                                                                            <TableCell>
                                                                                <Badge
                                                                                    variant={
                                                                                        (peer.banscore || 0) > 0
                                                                                            ? 'destructive'
                                                                                            : 'outline'
                                                                                    }
                                                                                >
                                                                                    {peer.banscore || 0}
                                                                                </Badge>
                                                                            </TableCell>
                                                                            <TableCell className="text-muted-foreground text-xs">
                                                                                {peer.conntime
                                                                                    ? formatDistanceToNow(
                                                                                          new Date(
                                                                                              peer.conntime * 1000,
                                                                                          ),
                                                                                          { addSuffix: true },
                                                                                      )
                                                                                    : 'Unknown'}
                                                                            </TableCell>
                                                                        </TableRow>
                                                                        {expandedPeers.has(peer.id) && (
                                                                            <TableRow>
                                                                                <TableCell
                                                                                    colSpan={8}
                                                                                    className="bg-muted/20"
                                                                                >
                                                                                    <Collapsible open>
                                                                                        <CollapsibleContent className="px-4 py-3">
                                                                                            <div className="flex flex-col gap-3">
                                                                                                <p className="text-sm font-medium">
                                                                                                    Detailed Connection
                                                                                                    Information
                                                                                                </p>
                                                                                                <div className="grid gap-4 md:grid-cols-2">
                                                                                                    <div className="flex flex-col gap-2">
                                                                                                        <div className="flex justify-between text-sm">
                                                                                                            <span className="text-muted-foreground">
                                                                                                                Local
                                                                                                                Address:
                                                                                                            </span>
                                                                                                            <span className="font-mono text-xs">
                                                                                                                {peer.addrlocal ||
                                                                                                                    'N/A'}
                                                                                                            </span>
                                                                                                        </div>
                                                                                                        <div className="flex justify-between text-sm">
                                                                                                            <span className="text-muted-foreground">
                                                                                                                Services:
                                                                                                            </span>
                                                                                                            <span className="font-mono text-xs">
                                                                                                                {peer.services ||
                                                                                                                    'N/A'}
                                                                                                            </span>
                                                                                                        </div>
                                                                                                        <div className="flex justify-between text-sm">
                                                                                                            <span className="text-muted-foreground">
                                                                                                                Time
                                                                                                                Offset:
                                                                                                            </span>
                                                                                                            <span>
                                                                                                                {peer.timeoffset ||
                                                                                                                    0}
                                                                                                                s
                                                                                                            </span>
                                                                                                        </div>
                                                                                                        <div className="flex justify-between text-sm">
                                                                                                            <span className="text-muted-foreground">
                                                                                                                Min
                                                                                                                Ping:
                                                                                                            </span>
                                                                                                            <span>
                                                                                                                {formatPingTime(
                                                                                                                    peer.minping,
                                                                                                                )}
                                                                                                            </span>
                                                                                                        </div>
                                                                                                        <div className="flex justify-between text-sm">
                                                                                                            <span className="text-muted-foreground">
                                                                                                                Starting
                                                                                                                Height:
                                                                                                            </span>
                                                                                                            <span>
                                                                                                                {(
                                                                                                                    peer.startingheight ||
                                                                                                                    0
                                                                                                                ).toLocaleString()}
                                                                                                            </span>
                                                                                                        </div>
                                                                                                    </div>
                                                                                                    <div className="flex flex-col gap-2">
                                                                                                        <div className="flex justify-between text-sm">
                                                                                                            <span className="text-muted-foreground">
                                                                                                                Last
                                                                                                                Send:
                                                                                                            </span>
                                                                                                            <span>
                                                                                                                {peer.lastsend
                                                                                                                    ? formatDistanceToNow(
                                                                                                                          new Date(
                                                                                                                              peer.lastsend *
                                                                                                                                  1000,
                                                                                                                          ),
                                                                                                                          {
                                                                                                                              addSuffix: true,
                                                                                                                          },
                                                                                                                      )
                                                                                                                    : 'Never'}
                                                                                                            </span>
                                                                                                        </div>
                                                                                                        <div className="flex justify-between text-sm">
                                                                                                            <span className="text-muted-foreground">
                                                                                                                Last
                                                                                                                Receive:
                                                                                                            </span>
                                                                                                            <span>
                                                                                                                {peer.lastrecv
                                                                                                                    ? formatDistanceToNow(
                                                                                                                          new Date(
                                                                                                                              peer.lastrecv *
                                                                                                                                  1000,
                                                                                                                          ),
                                                                                                                          {
                                                                                                                              addSuffix: true,
                                                                                                                          },
                                                                                                                      )
                                                                                                                    : 'Never'}
                                                                                                            </span>
                                                                                                        </div>
                                                                                                        <div className="flex justify-between text-sm">
                                                                                                            <span className="text-muted-foreground">
                                                                                                                Data
                                                                                                                Sent:
                                                                                                            </span>
                                                                                                            <span>
                                                                                                                {formatBytes(
                                                                                                                    peer.bytessent ||
                                                                                                                        0,
                                                                                                                )}
                                                                                                            </span>
                                                                                                        </div>
                                                                                                        <div className="flex justify-between text-sm">
                                                                                                            <span className="text-muted-foreground">
                                                                                                                Data
                                                                                                                Received:
                                                                                                            </span>
                                                                                                            <span>
                                                                                                                {formatBytes(
                                                                                                                    peer.bytesrecv ||
                                                                                                                        0,
                                                                                                                )}
                                                                                                            </span>
                                                                                                        </div>
                                                                                                        <div className="flex justify-between text-sm">
                                                                                                            <span className="text-muted-foreground">
                                                                                                                Relay
                                                                                                                TX:
                                                                                                            </span>
                                                                                                            <span>
                                                                                                                {peer.relaytxes
                                                                                                                    ? 'Yes'
                                                                                                                    : 'No'}
                                                                                                            </span>
                                                                                                        </div>
                                                                                                    </div>
                                                                                                </div>
                                                                                                {peer.inflight.length >
                                                                                                    0 && (
                                                                                                    <div className="mt-3">
                                                                                                        <p className="mb-2 text-sm font-medium">
                                                                                                            Blocks in
                                                                                                            Flight:
                                                                                                        </p>
                                                                                                        <div className="flex flex-wrap gap-1">
                                                                                                            {peer.inflight.map(
                                                                                                                (
                                                                                                                    block,
                                                                                                                ) => (
                                                                                                                    <Badge
                                                                                                                        key={
                                                                                                                            block
                                                                                                                        }
                                                                                                                        variant="outline"
                                                                                                                        className="text-xs"
                                                                                                                    >
                                                                                                                        {
                                                                                                                            block
                                                                                                                        }
                                                                                                                    </Badge>
                                                                                                                ),
                                                                                                            )}
                                                                                                        </div>
                                                                                                    </div>
                                                                                                )}
                                                                                            </div>
                                                                                        </CollapsibleContent>
                                                                                    </Collapsible>
                                                                                </TableCell>
                                                                            </TableRow>
                                                                        )}
                                                                    </React.Fragment>
                                                                ))}
                                                            </TableBody>
                                                        </Table>
                                                    </div>
                                                </>
                                            ) : (
                                                <Empty>
                                                    <EmptyHeader>
                                                        <EmptyMedia variant="icon">
                                                            <Users />
                                                        </EmptyMedia>
                                                        <EmptyTitle>No Connected Peers</EmptyTitle>
                                                        <EmptyDescription>
                                                            There are currently no peers connected to the blockchain
                                                            network.
                                                        </EmptyDescription>
                                                    </EmptyHeader>
                                                </Empty>
                                            )}
                                        </CardContent>
                                    </Card>
                                </TabsContent>
                            </>
                        ) : selectedTab !== 'status' && selectedTab !== 'streams' ? (
                            <TabsContent value={selectedTab}>
                                <Empty>
                                    <EmptyHeader>
                                        <EmptyMedia variant="icon">
                                            <Blocks />
                                        </EmptyMedia>
                                        <EmptyTitle>Live Chain Data Unavailable</EmptyTitle>
                                        <EmptyDescription>
                                            Retry the connection to load this section. Node Status is still available.
                                        </EmptyDescription>
                                    </EmptyHeader>
                                </Empty>
                            </TabsContent>
                        ) : null}
                        <TabsContent value="streams">
                            <div className="flex flex-col gap-6">
                                <div className="flex max-w-sm flex-col gap-2">
                                    <Label htmlFor="stream-filter">Filter streams</Label>
                                    <div className="flex items-center gap-2">
                                        <Input
                                            id="stream-filter"
                                            value={streamFilter}
                                            onChange={(event) => setStreamFilter(event.target.value)}
                                            placeholder="Name or stream ID"
                                        />
                                        {streamFilter && (
                                            <Button variant="ghost" size="sm" onClick={() => setStreamFilter('')}>
                                                Clear filter
                                            </Button>
                                        )}
                                    </div>
                                </div>
                                {overview ? (
                                    <Card>
                                        <CardHeader>
                                            <CardTitle>Blockchain Streams</CardTitle>
                                            <CardDescription>Data streams configured on the blockchain</CardDescription>
                                        </CardHeader>
                                        <CardContent>
                                            {visibleStreams.length === 0 ? (
                                                <Empty>
                                                    <EmptyHeader>
                                                        <EmptyMedia variant="icon">
                                                            {streams.length === 0 ? <Database /> : <SearchX />}
                                                        </EmptyMedia>
                                                        <EmptyTitle>
                                                            {streams.length === 0
                                                                ? 'No Streams Found'
                                                                : 'No Matching Blockchain Streams'}
                                                        </EmptyTitle>
                                                        <EmptyDescription>
                                                            {streams.length === 0
                                                                ? 'There are no blockchain streams configured yet.'
                                                                : 'Try a different stream name or ID.'}
                                                        </EmptyDescription>
                                                    </EmptyHeader>
                                                </Empty>
                                            ) : (
                                                <>
                                                    <div className="flex flex-col gap-3 md:hidden">
                                                        {visibleStreams.map((stream) => (
                                                            <Card key={stream.name} className="p-4">
                                                                <div className="flex flex-col gap-3">
                                                                    <div className="flex flex-col gap-2 sm:flex-row sm:items-start sm:justify-between">
                                                                        <div className="flex flex-col gap-0.5">
                                                                            <h3 className="font-medium break-all">
                                                                                {streamNames[stream.name] ??
                                                                                    stream.name}
                                                                            </h3>
                                                                            <span className="text-muted-foreground font-mono text-xs break-all">
                                                                                {stream.name}
                                                                            </span>
                                                                        </div>
                                                                        <div className="flex flex-wrap gap-1">
                                                                            {stream.subscribed && (
                                                                                <Badge
                                                                                    variant="default"
                                                                                    className="text-xs"
                                                                                >
                                                                                    Subscribed
                                                                                </Badge>
                                                                            )}
                                                                            {stream.synchronized && (
                                                                                <Badge
                                                                                    variant="secondary"
                                                                                    className="text-xs"
                                                                                >
                                                                                    Synced
                                                                                </Badge>
                                                                            )}
                                                                        </div>
                                                                    </div>
                                                                    <div className="grid grid-cols-2 gap-3 text-sm">
                                                                        <div>
                                                                            <div className="text-muted-foreground text-xs">
                                                                                Items
                                                                            </div>
                                                                            <div className="font-medium">
                                                                                {stream.items.toLocaleString()}
                                                                            </div>
                                                                        </div>
                                                                        <div>
                                                                            <div className="text-muted-foreground text-xs">
                                                                                Keys
                                                                            </div>
                                                                            <div className="font-medium">
                                                                                {stream.keys.toLocaleString()}
                                                                            </div>
                                                                        </div>
                                                                        <div>
                                                                            <div className="text-muted-foreground text-xs">
                                                                                Publishers
                                                                            </div>
                                                                            <div className="font-medium">
                                                                                {stream.publishers}
                                                                            </div>
                                                                        </div>
                                                                        <div>
                                                                            <div className="text-muted-foreground text-xs">
                                                                                Confirmed
                                                                            </div>
                                                                            <div className="font-medium">
                                                                                {stream.confirmed.toLocaleString()}
                                                                            </div>
                                                                        </div>
                                                                    </div>
                                                                </div>
                                                            </Card>
                                                        ))}
                                                    </div>
                                                    <div className="hidden overflow-x-auto md:block">
                                                        <Table>
                                                            <TableHeader>
                                                                <TableRow>
                                                                    <TableHead>Stream Name</TableHead>
                                                                    <TableHead>Items</TableHead>
                                                                    <TableHead>Keys</TableHead>
                                                                    <TableHead>Publishers</TableHead>
                                                                    <TableHead>Status</TableHead>
                                                                </TableRow>
                                                            </TableHeader>
                                                            <TableBody>
                                                                {visibleStreams.map((stream) => (
                                                                    <TableRow key={stream.name}>
                                                                        <TableCell>
                                                                            <div className="flex flex-col gap-0.5">
                                                                                <span className="font-medium">
                                                                                    {streamNames[stream.name] ??
                                                                                        stream.name}
                                                                                </span>
                                                                                <span className="text-muted-foreground font-mono text-xs">
                                                                                    {stream.name}
                                                                                </span>
                                                                            </div>
                                                                        </TableCell>
                                                                        <TableCell>
                                                                            {stream.items.toLocaleString()}
                                                                        </TableCell>
                                                                        <TableCell>
                                                                            {stream.keys.toLocaleString()}
                                                                        </TableCell>
                                                                        <TableCell>{stream.publishers}</TableCell>
                                                                        <TableCell>
                                                                            <div className="flex flex-wrap gap-1">
                                                                                {stream.subscribed && (
                                                                                    <Badge variant="default">
                                                                                        Subscribed
                                                                                    </Badge>
                                                                                )}
                                                                                {stream.synchronized && (
                                                                                    <Badge variant="secondary">
                                                                                        Synced
                                                                                    </Badge>
                                                                                )}
                                                                            </div>
                                                                        </TableCell>
                                                                    </TableRow>
                                                                ))}
                                                            </TableBody>
                                                        </Table>
                                                    </div>
                                                </>
                                            )}
                                        </CardContent>
                                    </Card>
                                ) : (
                                    <Empty>
                                        <EmptyHeader>
                                            <EmptyMedia variant="icon">
                                                <Database />
                                            </EmptyMedia>
                                            <EmptyTitle>Live Streams Unavailable</EmptyTitle>
                                            <EmptyDescription>
                                                Retry the RPC connection to load live stream data.
                                            </EmptyDescription>
                                        </EmptyHeader>
                                    </Empty>
                                )}
                                {canViewMirror &&
                                    (mirrorStatus && !mirrorRequestError ? (
                                        <Card>
                                            <CardHeader>
                                                <CardTitle className="flex items-center gap-2">
                                                    <Database />
                                                    Mirror Stream Breakdown
                                                </CardTitle>
                                                <CardDescription>
                                                    PostgreSQL record counts by stream, separate from live blockchain
                                                    item counts
                                                </CardDescription>

                                                <CardAction>
                                                    <Button
                                                        variant="outline"
                                                        size="sm"
                                                        onClick={reloadMirror}
                                                        disabled={mirrorRefreshing}
                                                    >
                                                        {mirrorRefreshing ? (
                                                            <Spinner data-icon="inline-start" />
                                                        ) : (
                                                            <RefreshCw data-icon="inline-start" />
                                                        )}
                                                        Refresh mirror
                                                    </Button>
                                                </CardAction>
                                            </CardHeader>
                                            <CardContent>
                                                {mirrorStatus.total_records === 0 ? (
                                                    <Empty>
                                                        <EmptyHeader>
                                                            <EmptyMedia variant="icon">
                                                                <Database />
                                                            </EmptyMedia>
                                                            <EmptyTitle>No Mirrored Records</EmptyTitle>
                                                            <EmptyDescription>
                                                                Run <code>laravel blockchain:sync</code> to populate the
                                                                mirror.
                                                            </EmptyDescription>
                                                        </EmptyHeader>
                                                    </Empty>
                                                ) : visibleMirrorStreams.length === 0 ? (
                                                    <Empty>
                                                        <EmptyHeader>
                                                            <EmptyMedia variant="icon">
                                                                <SearchX />
                                                            </EmptyMedia>
                                                            <EmptyTitle>No Matching Mirror Streams</EmptyTitle>
                                                            <EmptyDescription>
                                                                Try a different stream name or ID.
                                                            </EmptyDescription>
                                                        </EmptyHeader>
                                                    </Empty>
                                                ) : (
                                                    <Table>
                                                        <TableHeader>
                                                            <TableRow>
                                                                <TableHead>Stream</TableHead>
                                                                <TableHead className="text-right">Records</TableHead>
                                                                <TableHead className="text-right">Share</TableHead>
                                                            </TableRow>
                                                        </TableHeader>
                                                        <TableBody>
                                                            {visibleMirrorStreams.map(([stream, count]) => (
                                                                <TableRow key={stream}>
                                                                    <TableCell>
                                                                        <div className="flex flex-col gap-0.5">
                                                                            <span className="font-medium">
                                                                                {mirrorStatus.stream_names[stream] ??
                                                                                    stream}
                                                                            </span>
                                                                            <span className="text-muted-foreground font-mono text-xs">
                                                                                {stream}
                                                                            </span>
                                                                        </div>
                                                                    </TableCell>
                                                                    <TableCell className="text-right">
                                                                        {count.toLocaleString()}
                                                                    </TableCell>
                                                                    <TableCell className="text-right">
                                                                        {mirrorStatus.total_records > 0
                                                                            ? `${((count / mirrorStatus.total_records) * 100).toFixed(1)}%`
                                                                            : '0%'}
                                                                    </TableCell>
                                                                </TableRow>
                                                            ))}
                                                        </TableBody>
                                                    </Table>
                                                )}
                                            </CardContent>
                                        </Card>
                                    ) : (
                                        mirrorFeedback
                                    ))}
                            </div>
                        </TabsContent>
                        {/* Node Status Tab */}
                        <TabsContent value="status">
                            <div className="flex flex-col gap-6">
                                {health ? (
                                    <div className="flex flex-col gap-6">
                                        {/* Overall Health Status */}
                                        <Card
                                            className={
                                                isHealthy
                                                    ? 'border-primary/30 bg-primary/5'
                                                    : 'border-destructive/30 bg-destructive/5'
                                            }
                                        >
                                            <CardHeader>
                                                <div className="flex items-center justify-between">
                                                    <div className="flex items-center gap-3">
                                                        {isHealthy ? (
                                                            <CheckCircle className="text-primary" />
                                                        ) : (
                                                            <XCircle className="text-destructive" />
                                                        )}
                                                        <div>
                                                            <CardTitle className="text-2xl">
                                                                {isHealthy
                                                                    ? 'RPC Node Reachable'
                                                                    : 'RPC Node Unavailable'}
                                                            </CardTitle>
                                                            <CardDescription>
                                                                Last checked:{' '}
                                                                {new Date(health.checked_at).toLocaleString()}
                                                            </CardDescription>
                                                        </div>
                                                    </div>
                                                    <Badge
                                                        variant={isHealthy ? 'default' : 'destructive'}
                                                        className="px-4 py-2 text-lg"
                                                    >
                                                        {health.status.toUpperCase()}
                                                    </Badge>
                                                </div>
                                            </CardHeader>
                                        </Card>

                                        <div className="grid gap-6 md:grid-cols-2">
                                            {/* Queue Metrics */}
                                            <Card>
                                                <CardHeader>
                                                    <div className="flex items-center gap-2">
                                                        <Activity />
                                                        <CardTitle>Queue Status</CardTitle>
                                                    </div>
                                                    <CardDescription>Background job processing metrics</CardDescription>
                                                </CardHeader>
                                                <CardContent className="flex flex-col gap-3 p-4 sm:p-6">
                                                    <div className="flex justify-between text-sm">
                                                        <span className="text-muted-foreground">Pending Jobs</span>
                                                        <Badge variant="secondary">{health.queue.pending_jobs}</Badge>
                                                    </div>
                                                    <div className="flex justify-between text-sm">
                                                        <span className="text-muted-foreground">Failed Jobs (24h)</span>
                                                        <Badge
                                                            variant={
                                                                health.queue.failed_jobs_24h > 0
                                                                    ? 'destructive'
                                                                    : 'secondary'
                                                            }
                                                        >
                                                            {health.queue.failed_jobs_24h}
                                                        </Badge>
                                                    </div>

                                                    {health.queue.failed_jobs_24h > 0 && (
                                                        <div className="bg-destructive/10 dark:bg-destructive/10/20 rounded-lg border border-red-200 p-3 wrap-break-word dark:border-red-900">
                                                            <p className="text-destructive dark:text-destructive text-sm">
                                                                {health.queue.failed_jobs_24h} job
                                                                {health.queue.failed_jobs_24h !== 1 ? 's' : ''} failed
                                                                in the last 24 hours. Check the failed jobs queue for
                                                                details.
                                                            </p>
                                                        </div>
                                                    )}
                                                </CardContent>
                                            </Card>

                                            {/* Document Metrics */}
                                            <Card>
                                                <CardHeader>
                                                    <div className="flex items-center gap-2">
                                                        <FileText />
                                                        <CardTitle>Document Publishing</CardTitle>
                                                    </div>
                                                    <CardDescription>
                                                        Documents waiting for or missing their blockchain write
                                                    </CardDescription>
                                                </CardHeader>
                                                <CardContent className="flex flex-col gap-3 p-4 sm:p-6">
                                                    <div className="flex justify-between text-sm">
                                                        <span className="text-muted-foreground">Pending (1h)</span>
                                                        <Badge
                                                            variant={
                                                                health.documents.pending_1h > 0
                                                                    ? 'secondary'
                                                                    : 'secondary'
                                                            }
                                                        >
                                                            {health.documents.pending_1h}
                                                        </Badge>
                                                    </div>
                                                    <div className="flex justify-between text-sm">
                                                        <span className="text-muted-foreground">Failed (24h)</span>
                                                        <Badge
                                                            variant={
                                                                health.documents.failed_24h > 0
                                                                    ? 'destructive'
                                                                    : 'secondary'
                                                            }
                                                        >
                                                            {health.documents.failed_24h}
                                                        </Badge>
                                                    </div>

                                                    {health.documents.failed_24h > 0 && (
                                                        <div className="bg-destructive/10 dark:bg-destructive/10/20 rounded-lg border border-red-200 p-3 wrap-break-word dark:border-red-900">
                                                            <p className="text-destructive dark:text-destructive text-sm">
                                                                {health.documents.failed_24h} document
                                                                {health.documents.failed_24h !== 1 ? 's' : ''} could not
                                                                be written to the blockchain in the last 24 hours.
                                                            </p>
                                                        </div>
                                                    )}
                                                </CardContent>
                                            </Card>
                                        </div>

                                        {/* Recommendations */}
                                        {(!isHealthy ||
                                            health.queue.failed_jobs_24h > 0 ||
                                            health.documents.failed_24h > 0) && (
                                            <Card className="bg-muted/50/50 dark:bg-muted/50/20 border-amber-200 dark:border-amber-900">
                                                <CardHeader>
                                                    <div className="flex items-center gap-2">
                                                        <AlertCircle />
                                                        <CardTitle>Recommended Actions</CardTitle>
                                                    </div>
                                                </CardHeader>
                                                <CardContent className="p-4 sm:p-6">
                                                    <ul className="flex list-inside list-disc flex-col gap-2 text-sm wrap-break-word">
                                                        {!isHealthy && (
                                                            <li>
                                                                The blockchain node did not answer - check the node and
                                                                its RPC credentials.
                                                            </li>
                                                        )}
                                                        {health.queue.failed_jobs_24h > 0 && (
                                                            <li>
                                                                Review failed jobs with{' '}
                                                                <code className="dark:bg-muted/10 rounded bg-black/10 px-1 py-0.5 text-xs">
                                                                    queue:failed
                                                                </code>
                                                            </li>
                                                        )}
                                                        {health.documents.failed_24h > 0 && (
                                                            <li>
                                                                Retry the documents that failed to publish to the
                                                                blockchain.
                                                            </li>
                                                        )}
                                                    </ul>
                                                </CardContent>
                                            </Card>
                                        )}
                                    </div>
                                ) : (
                                    <Card>
                                        <CardContent>
                                            <Empty>
                                                <EmptyHeader>
                                                    <EmptyMedia variant="icon">
                                                        <Shield />
                                                    </EmptyMedia>
                                                    <EmptyTitle>Health Data Unavailable</EmptyTitle>
                                                    <EmptyDescription>
                                                        The current health check could not be loaded. Try refreshing the
                                                        blockchain data.
                                                    </EmptyDescription>
                                                </EmptyHeader>
                                            </Empty>
                                        </CardContent>
                                    </Card>
                                )}
                                {canViewMirror &&
                                    (mirrorStatus && !mirrorRequestError ? (
                                        <div className="flex flex-col gap-6">
                                            {/* Health Overview */}
                                            <Card>
                                                <CardHeader>
                                                    <CardTitle className="flex items-center gap-2">
                                                        <Database />
                                                        Mirror Health
                                                    </CardTitle>
                                                    <CardDescription>
                                                        The procurement mirror stores blockchain records in PostgreSQL
                                                        for fast queries. Health summarizes the recorded mirror state
                                                        and unresolved integrity findings.
                                                    </CardDescription>

                                                    <CardAction>
                                                        <Button
                                                            variant="outline"
                                                            size="sm"
                                                            onClick={reloadMirror}
                                                            disabled={mirrorRefreshing}
                                                        >
                                                            {mirrorRefreshing ? (
                                                                <Spinner data-icon="inline-start" />
                                                            ) : (
                                                                <RefreshCw data-icon="inline-start" />
                                                            )}
                                                            Refresh mirror
                                                        </Button>
                                                    </CardAction>
                                                </CardHeader>
                                                <CardContent>
                                                    <div className="grid grid-cols-1 gap-6 sm:grid-cols-2 lg:grid-cols-4">
                                                        <div className="flex flex-col gap-2">
                                                            <p className="text-muted-foreground text-sm">
                                                                Total Records
                                                            </p>
                                                            <p className="text-2xl font-bold">
                                                                {mirrorStatus.total_records.toLocaleString()}
                                                            </p>
                                                        </div>
                                                        <div className="flex flex-col gap-2">
                                                            <p className="text-muted-foreground text-sm">
                                                                Unresolved Breaches
                                                            </p>
                                                            <p
                                                                className={`text-2xl font-bold ${mirrorStatus.unresolved_breaches > 0 ? 'text-destructive' : 'text-primary'}`}
                                                            >
                                                                {mirrorStatus.unresolved_breaches}
                                                            </p>
                                                        </div>
                                                        <div className="flex flex-col gap-2">
                                                            <p className="text-muted-foreground text-sm">Last Sync</p>
                                                            <p className="text-sm font-medium">
                                                                {mirrorStatus.last_sync
                                                                    ? new Date(mirrorStatus.last_sync).toLocaleString()
                                                                    : 'Not recorded'}
                                                            </p>
                                                        </div>
                                                        <div className="flex flex-col gap-2">
                                                            <p className="text-muted-foreground text-sm">
                                                                Latest Recorded Finding
                                                            </p>
                                                            <p className="text-sm font-medium">
                                                                {mirrorStatus.last_audit_run
                                                                    ? new Date(
                                                                          mirrorStatus.last_audit_run,
                                                                      ).toLocaleString()
                                                                    : 'Not recorded'}
                                                            </p>
                                                        </div>
                                                        <div className="flex flex-col gap-2">
                                                            <p className="text-muted-foreground text-sm">
                                                                Pending Repairs
                                                            </p>
                                                            <p
                                                                className={`text-sm font-medium ${mirrorStatus.pending_repairs > 0 ? 'text-muted-foreground dark:text-muted-foreground' : ''}`}
                                                            >
                                                                {mirrorStatus.pending_repairs}
                                                            </p>
                                                        </div>
                                                    </div>

                                                    <div className="mt-6 flex flex-col gap-2">
                                                        <div className="flex items-center justify-between text-sm">
                                                            <span>Integrity Score</span>
                                                            <span className="font-medium">
                                                                {healthPercentage.toFixed(1)}%
                                                            </span>
                                                        </div>
                                                        <Progress value={healthPercentage} className="h-3" />
                                                        <p className="text-muted-foreground flex items-start gap-1.5 text-xs">
                                                            <IntegrityIcon
                                                                aria-hidden="true"
                                                                className="size-4 shrink-0"
                                                            />
                                                            {integrityMessage}
                                                        </p>
                                                    </div>
                                                </CardContent>
                                            </Card>

                                            {/* Breach Breakdown */}
                                            <Card>
                                                <CardHeader>
                                                    <CardTitle className="flex items-center gap-2">
                                                        <ShieldAlert />
                                                        Unresolved Breaches by Type
                                                    </CardTitle>
                                                    <CardDescription>
                                                        Breach types indicate how the mirror diverges from the
                                                        blockchain. Critical breaches (hash/content mismatch) suggest
                                                        database tampering.
                                                    </CardDescription>
                                                </CardHeader>
                                                <CardContent>
                                                    {Object.keys(mirrorStatus.breach_counts).length === 0 ? (
                                                        <Empty>
                                                            <EmptyHeader>
                                                                <EmptyMedia variant="icon">
                                                                    <CheckCircle2 />
                                                                </EmptyMedia>
                                                                <EmptyTitle>No Unresolved Breaches</EmptyTitle>
                                                                <EmptyDescription>
                                                                    No unresolved breaches are recorded in the mirror.
                                                                </EmptyDescription>
                                                            </EmptyHeader>
                                                        </Empty>
                                                    ) : (
                                                        <Table>
                                                            <TableHeader>
                                                                <TableRow>
                                                                    <TableHead>Breach Type</TableHead>
                                                                    <TableHead className="text-right">Count</TableHead>
                                                                    <TableHead>Severity</TableHead>
                                                                </TableRow>
                                                            </TableHeader>
                                                            <TableBody>
                                                                {Object.entries(mirrorStatus.breach_counts).map(
                                                                    ([type, count]) => {
                                                                        const severity =
                                                                            type === 'hash_mismatch' ||
                                                                            type === 'content_mismatch'
                                                                                ? 'critical'
                                                                                : type === 'user_address_tampered'
                                                                                  ? 'high'
                                                                                  : type === 'unauthorized_publisher'
                                                                                    ? 'medium'
                                                                                    : 'low';
                                                                        return (
                                                                            <TableRow key={type}>
                                                                                <TableCell className="font-medium">
                                                                                    {BREACH_TYPE_LABELS[type] ?? type}
                                                                                </TableCell>
                                                                                <TableCell className="text-right">
                                                                                    <Badge
                                                                                        variant={
                                                                                            severity === 'critical'
                                                                                                ? 'destructive'
                                                                                                : 'secondary'
                                                                                        }
                                                                                    >
                                                                                        {count}
                                                                                    </Badge>
                                                                                </TableCell>
                                                                                <TableCell>
                                                                                    <Badge
                                                                                        className={
                                                                                            severity === 'critical'
                                                                                                ? 'bg-destructive/20 text-destructive dark:bg-destructive/20/30 dark:text-destructive'
                                                                                                : severity === 'high'
                                                                                                  ? 'bg-muted text-muted-foreground dark:bg-muted/30 dark:text-muted-foreground'
                                                                                                  : severity ===
                                                                                                      'medium'
                                                                                                    ? 'bg-muted text-muted-foreground dark:bg-muted/30 dark:text-muted-foreground'
                                                                                                    : 'bg-primary/20 text-primary dark:bg-primary/20/30 dark:text-primary'
                                                                                        }
                                                                                    >
                                                                                        {severity}
                                                                                    </Badge>
                                                                                </TableCell>
                                                                            </TableRow>
                                                                        );
                                                                    },
                                                                )}
                                                            </TableBody>
                                                        </Table>
                                                    )}
                                                </CardContent>
                                            </Card>

                                            {/* Quick Actions */}
                                            <Card>
                                                <CardHeader>
                                                    <CardTitle>Available Actions</CardTitle>
                                                    <CardDescription>
                                                        Laravel for Rust commands and integrity review
                                                    </CardDescription>
                                                </CardHeader>
                                                <CardContent>
                                                    <div className="flex flex-col gap-2 text-sm">
                                                        <div className="flex items-center gap-2">
                                                            <code className="bg-muted rounded px-2 py-1">
                                                                laravel blockchain:sync
                                                            </code>
                                                            <span className="text-muted-foreground">
                                                                Synchronize normalized records from MultiChain
                                                            </span>
                                                        </div>
                                                        <div className="flex items-center gap-2">
                                                            <Link
                                                                className="text-primary underline-offset-4 hover:underline"
                                                                href="/admin/integrity-breaches"
                                                            >
                                                                Review integrity breaches
                                                            </Link>
                                                            <span className="text-muted-foreground">
                                                                Repair supported pending findings or review manual cases
                                                            </span>
                                                        </div>
                                                    </div>
                                                </CardContent>
                                            </Card>
                                        </div>
                                    ) : (
                                        mirrorFeedback
                                    ))}
                            </div>
                        </TabsContent>
                    </div>
                </Tabs>
            </div>
        </AppLayout>
    );
}
