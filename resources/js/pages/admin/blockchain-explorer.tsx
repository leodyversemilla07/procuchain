import { ExplorerTabs } from '@/components/admin/blockchain-explorer/explorer-tabs';
import { HealthTab } from '@/components/admin/blockchain-explorer/health-tab';
import { MirrorStatusTab } from '@/components/admin/blockchain-explorer/mirror-status-tab';
import { NetworkStatusCard } from '@/components/admin/blockchain-explorer/network-status-card';
import { OverviewStatsGrid } from '@/components/admin/blockchain-explorer/overview-stats-grid';
import { SearchBar } from '@/components/admin/blockchain-explorer/search-bar';
import { HeroCard } from '@/components/hero-card';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Spinner } from '@/components/ui/spinner';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useBlockchainExplorer } from '@/hooks/use-blockchain-explorer';
import AppLayout from '@/layouts/app-layout';
import type { AddressInfo, BlockInfo, BlockchainOverview, HealthStatus, PeerInfo, StreamInfo } from '@/types';
import { Head, router } from '@inertiajs/react';
import { Blocks, RefreshCw } from 'lucide-react';

const tabs = [
    { value: 'overview', label: 'Overview' },
    { value: 'blocks', label: 'Blocks' },
    { value: 'streams', label: 'Streams' },
    { value: 'addresses', label: 'Addresses' },
    { value: 'peers', label: 'Peers' },
    { value: 'search', label: 'Search' },
    { value: 'health', label: 'Health' },
    { value: 'mirror', label: 'Mirror Status' },
] as const;

interface BlockchainExplorerProps {
    overview: BlockchainOverview | null;
    latestBlocks: BlockInfo[];
    streams: StreamInfo[];
    addresses: AddressInfo[];
    peers: PeerInfo[];
    health: HealthStatus | null;
    error?: string;
}

export default function BlockchainExplorer({
    overview,
    latestBlocks,
    streams,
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
        searchResults,
        expandedBlocks,
        expandedPeers,
        isResetDialogOpen,
        setIsResetDialogOpen,
        isHealthy,
        isCircuitOpen,
        handleSearch,
        handleResetCircuitBreaker,
        handleRefresh,
        toggleBlockExpansion,
        togglePeerExpansion,
    } = useBlockchainExplorer({ overview, latestBlocks, streams, addresses, peers, health });
    const selectedTabLabel = tabs.find((tab) => tab.value === selectedTab)?.label ?? 'Select a tab';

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
                        <OverviewStatsGrid
                            isRefreshing={isRefreshing}
                            overview={overview}
                            streams={streams}
                            addresses={addresses}
                        />
                        <Tabs value={selectedTab} onValueChange={setSelectedTab} className="flex-1 flex-col gap-4">
                            <div className="md:hidden">
                                <Select value={selectedTab} onValueChange={(value) => value && setSelectedTab(value)}>
                                    <SelectTrigger className="w-full">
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
                            <TabsList variant="line" className="hidden flex-wrap items-center gap-1 md:flex">
                                {tabs.map((tab) => (
                                    <TabsTrigger key={tab.value} value={tab.value}>
                                        <Blocks data-icon="inline-start" />
                                        {tab.label}
                                    </TabsTrigger>
                                ))}
                            </TabsList>
                            <div className="rounded-lg border p-4 sm:p-6">
                                <ExplorerTabs
                                    overview={overview}
                                    latestBlocks={latestBlocks}
                                    streams={streams}
                                    addresses={addresses}
                                    peers={peers}
                                    searchResults={searchResults}
                                    searchQuery={searchQuery}
                                    expandedBlocks={expandedBlocks}
                                    expandedPeers={expandedPeers}
                                    onToggleBlockExpansion={toggleBlockExpansion}
                                    onTogglePeerExpansion={togglePeerExpansion}
                                />
                                <TabsContent value="health">
                                    <HealthTab
                                        health={health}
                                        isHealthy={isHealthy}
                                        isCircuitOpen={isCircuitOpen}
                                        isResetDialogOpen={isResetDialogOpen}
                                        setIsResetDialogOpen={setIsResetDialogOpen}
                                        handleResetCircuitBreaker={handleResetCircuitBreaker}
                                    />
                                </TabsContent>
                                <TabsContent value="mirror">
                                    <MirrorStatusTab />
                                </TabsContent>
                            </div>
                        </Tabs>
                    </>
                )}
            </div>
        </AppLayout>
    );
}
