import { HealthTab } from '@/components/admin/blockchain-explorer/health-tab';
import { MirrorStatusTab } from '@/components/admin/blockchain-explorer/mirror-status-tab';
import { NetworkStatusCard } from '@/components/admin/blockchain-explorer/network-status-card';
import { OverviewStatsGrid } from '@/components/admin/blockchain-explorer/overview-stats-grid';
import { SearchBar } from '@/components/admin/blockchain-explorer/search-bar';
import { HeroCard } from '@/components/hero-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Collapsible, CollapsibleContent } from '@/components/ui/collapsible';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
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
import type { AddressInfo, BlockInfo, BlockchainOverview, HealthStatus, PeerInfo, StreamInfo } from '@/types';
import { Head, router } from '@inertiajs/react';
import { formatDistanceToNow } from 'date-fns';
import {
    Blocks,
    ChevronRight,
    Database,
    HeartPulse,
    LayoutDashboard,
    RefreshCw,
    SearchX,
    Users,
    Wallet,
    X,
} from 'lucide-react';
import React from 'react';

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

function SearchResultCard({ title, data, fields }: { title: string; data: object; fields: SearchResultField[] }) {
    const record = data as Record<string, unknown>;
    const rows = fields.filter(([, key]) => record[key] !== undefined && record[key] !== null);

    return (
        <Card>
            <CardHeader>
                <CardTitle>{title}</CardTitle>
            </CardHeader>
            <CardContent>
                <dl className="flex flex-col gap-2 text-sm">
                    {rows.map(([label, key]) => (
                        <div key={key} className="flex items-baseline justify-between gap-4">
                            <dt className="text-muted-foreground font-medium">{label}</dt>
                            <dd className="text-right font-mono text-xs break-all">{formatSearchValue(record[key])}</dd>
                        </div>
                    ))}
                </dl>
                <details className="mt-4">
                    <summary className="text-muted-foreground cursor-pointer text-xs">Raw response</summary>
                    <pre className="mt-2 max-h-64 overflow-auto text-xs whitespace-pre-wrap">
                        {JSON.stringify(data, null, 2)}
                    </pre>
                </details>
            </CardContent>
        </Card>
    );
}

interface BlockchainExplorerProps {
    overview: BlockchainOverview | null;
    latestBlocks: BlockInfo[];
    streams: StreamInfo[];
    streamNames: Record<string, string>;
    addresses: AddressInfo[];
    peers: PeerInfo[];
    health: HealthStatus | null;
    error?: string;
}

export default function BlockchainExplorer({
    overview,
    latestBlocks,
    streams,
    streamNames,
    addresses,
    peers,
    health,
    error,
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
        isHealthy,
        handleSearch,
        handleRefresh,
        toggleBlockExpansion,
        togglePeerExpansion,
    } = useBlockchainExplorer({ overview, latestBlocks, streams, addresses, peers, health });
    const selectedTabLabel = tabs.find((tab) => tab.value === selectedTab)?.label ?? 'Select a tab';
    const searchResults = search?.results;

    return (
        <AppLayout
            breadcrumbs={[
                { title: 'Admin', href: '/admin/dashboard' },
                { title: 'Blockchain Explorer', href: '/admin/blockchain-explorer' },
            ]}
        >
            <Head title="Blockchain Explorer" />
            <div className="from-background to-muted/20 flex h-full flex-1 flex-col gap-4 rounded-xl bg-linear-to-b p-4 sm:gap-6 sm:p-6">
                {error ? (
                    <Card className="border-destructive">
                        <CardHeader>
                            <CardTitle className="text-destructive">Connection Error</CardTitle>
                            <CardDescription>{error}</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <Button onClick={() => router.reload()}>Retry Connection</Button>
                        </CardContent>
                    </Card>
                ) : (
                    <>
                        <NetworkStatusCard overview={overview} autoRefresh={autoRefresh} />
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
                                        {isRefreshing ? 'Refreshing…' : 'Refresh'}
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
                        <SearchBar
                            searchQuery={searchQuery}
                            isSearching={isSearching}
                            onSearchQueryChange={setSearchQuery}
                            onSearch={handleSearch}
                        />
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
                                            {searchResults.block && (
                                                <SearchResultCard
                                                    title="Block"
                                                    data={searchResults.block}
                                                    fields={blockFields}
                                                />
                                            )}
                                            {searchResults.transaction && (
                                                <SearchResultCard
                                                    title="Transaction"
                                                    data={searchResults.transaction}
                                                    fields={transactionFields}
                                                />
                                            )}
                                            {searchResults.address && (
                                                <SearchResultCard
                                                    title="Address"
                                                    data={searchResults.address}
                                                    fields={addressFields}
                                                />
                                            )}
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
                        <OverviewStatsGrid
                            isRefreshing={isRefreshing}
                            overview={overview}
                            streams={streams}
                            addresses={addresses}
                        />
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
                                {/* Overview Tab */}
                                <TabsContent value="overview">
                                    {overview && (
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
                                                            <dd className="text-right sm:text-left">
                                                                {overview.chain}
                                                            </dd>
                                                        </div>
                                                        <div className="flex justify-between gap-4 sm:grid sm:grid-cols-[140px_1fr]">
                                                            <dt className="text-muted-foreground font-medium">
                                                                Protocol Version
                                                            </dt>
                                                            <dd className="text-right sm:text-left">
                                                                {overview.protocol}
                                                            </dd>
                                                        </div>
                                                        <div className="flex justify-between gap-4 sm:grid sm:grid-cols-[140px_1fr]">
                                                            <dt className="text-muted-foreground font-medium">
                                                                Blocks
                                                            </dt>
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
                                                            <dt className="text-muted-foreground font-medium">
                                                                Streams
                                                            </dt>
                                                            <dd className="text-right sm:text-left">
                                                                {streams.length}
                                                            </dd>
                                                        </div>
                                                        <div className="flex justify-between gap-4 sm:grid sm:grid-cols-[140px_1fr]">
                                                            <dt className="text-muted-foreground font-medium">
                                                                Addresses
                                                            </dt>
                                                            <dd className="text-right sm:text-left">
                                                                {addresses.length}
                                                            </dd>
                                                        </div>
                                                    </dl>
                                                </CardContent>
                                            </Card>

                                            <Card>
                                                <CardHeader>
                                                    <CardTitle>Node Information</CardTitle>
                                                    <CardDescription>
                                                        Local node details and configuration
                                                    </CardDescription>
                                                </CardHeader>
                                                <CardContent>
                                                    <dl className="flex flex-col gap-3 text-sm">
                                                        <div className="flex justify-between gap-4 sm:grid sm:grid-cols-[140px_1fr]">
                                                            <dt className="text-muted-foreground font-medium">
                                                                Version
                                                            </dt>
                                                            <dd className="text-right sm:text-left">
                                                                {overview.version}
                                                            </dd>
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
                                                    <CardDescription>
                                                        Latest blocks added to the blockchain
                                                    </CardDescription>
                                                </CardHeader>
                                                <CardContent>
                                                    <div className="flex flex-col gap-3 md:hidden">
                                                        {latestBlocks.slice(0, 10).map((block) => (
                                                            <Card key={block.hash} className="p-3">
                                                                <div className="flex flex-col gap-2">
                                                                    <div className="flex items-center justify-between gap-2">
                                                                        <Badge variant="outline" className="text-xs">
                                                                            #{block.height}
                                                                        </Badge>
                                                                        <span className="text-muted-foreground text-xs">
                                                                            {formatDistanceToNow(
                                                                                new Date(block.time * 1000),
                                                                                { addSuffix: true },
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
                                                                    <TableHead className="text-right">Size</TableHead>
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
                                                </CardContent>
                                            </Card>
                                        </div>
                                    )}
                                </TabsContent>

                                {/* Blocks Tab */}
                                <TabsContent value="blocks">
                                    <Card>
                                        <CardHeader>
                                            <CardTitle>Recent Blocks</CardTitle>
                                            <CardDescription>Latest blocks mined on the blockchain</CardDescription>
                                        </CardHeader>
                                        <CardContent>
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
                                                                        <Badge variant="outline">#{block.height}</Badge>
                                                                        <span className="text-muted-foreground text-xs">
                                                                            {formatDistanceToNow(
                                                                                new Date(block.time * 1000),
                                                                                { addSuffix: true },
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
                                                                        expandedBlocks.has(block.hash) && 'rotate-90',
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
                                                                    onClick={() => toggleBlockExpansion(block.hash)}
                                                                >
                                                                    <TableCell>
                                                                        <ChevronRight
                                                                            className={cn(
                                                                                'text-muted-foreground h-4 w-4 transition-transform',
                                                                                expandedBlocks.has(block.hash) &&
                                                                                    'rotate-90',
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
                                                                    <TableCell>{formatBytes(block.size)}</TableCell>
                                                                    <TableCell className="text-muted-foreground text-xs">
                                                                        <div className="flex flex-col gap-1">
                                                                            <span>
                                                                                {formatBlockchainDate(block.time)}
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
                                                                        <TableCell colSpan={7} className="bg-muted/20">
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
                                                                                                    Miner Address:
                                                                                                </span>
                                                                                                <span className="font-mono break-all">
                                                                                                    {block.miner}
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
                                                                                                    Transaction Count:
                                                                                                </span>
                                                                                                <span>
                                                                                                    {block.tx_count}{' '}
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
                                        </CardContent>
                                    </Card>
                                </TabsContent>

                                {/* Streams Tab */}
                                <TabsContent value="streams">
                                    <Card>
                                        <CardHeader>
                                            <CardTitle>Blockchain Streams</CardTitle>
                                            <CardDescription>Data streams configured on the blockchain</CardDescription>
                                        </CardHeader>
                                        <CardContent>
                                            {streams.length === 0 ? (
                                                <Empty>
                                                    <EmptyHeader>
                                                        <EmptyMedia variant="icon">
                                                            <Database />
                                                        </EmptyMedia>
                                                        <EmptyTitle>No Streams Found</EmptyTitle>
                                                        <EmptyDescription>
                                                            There are no blockchain streams configured yet.
                                                        </EmptyDescription>
                                                    </EmptyHeader>
                                                </Empty>
                                            ) : (
                                                <>
                                                    <div className="flex flex-col gap-3 md:hidden">
                                                        {streams.map((stream) => (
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
                                                                {streams.map((stream) => (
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

                                {/* Node Status Tab */}
                                <TabsContent value="status">
                                    <div className="flex flex-col gap-6">
                                        <HealthTab health={health} isHealthy={isHealthy} />
                                        <MirrorStatusTab />
                                    </div>
                                </TabsContent>
                            </div>
                        </Tabs>
                    </>
                )}
            </div>
        </AppLayout>
    );
}
