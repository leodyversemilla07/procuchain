import type { BlockchainExplorerData, SearchResults } from '@/types';
import { router, usePoll } from '@inertiajs/react';
import { useCallback, useEffect, useState } from 'react';
import { toast } from 'sonner';

export function useBlockchainExplorer() {
    const [searchQuery, setSearchQuery] = useState('');
    const [selectedTab, setSelectedTab] = useState('overview');
    const [isRefreshing, setIsRefreshing] = useState(false);
    const [autoRefresh, setAutoRefresh] = useState(false);
    const [isSearching, setIsSearching] = useState(false);
    const [search, setSearch] = useState<{ query: string; results: SearchResults } | null>(null);
    const [expandedBlocks, setExpandedBlocks] = useState<Set<string>>(new Set());
    const [expandedPeers, setExpandedPeers] = useState<Set<number>>(new Set());

    const { stop, start } = usePoll(
        30000,
        {
            only: ['snapshot'],
        },
        {
            autoStart: false,
            keepAlive: false,
        },
    );

    useEffect(() => {
        if (autoRefresh) {
            start();
        } else {
            stop();
        }
        return () => stop();
    }, [autoRefresh, start, stop]);

    const clearSearchResults = useCallback(() => {
        setSearch(null);
        setSearchQuery('');
    }, []);

    const handleSearch = useCallback(async () => {
        const query = searchQuery.trim();
        if (!query) {
            toast.error('Please enter a search query');
            return;
        }

        setIsSearching(true);
        try {
            const response = await fetch(`/admin/blockchain-explorer/search?query=${encodeURIComponent(query)}`, {
                credentials: 'same-origin',
                headers: { Accept: 'application/json' },
            });
            if (!response.ok) throw new Error(`HTTP ${response.status}`);
            const data = (await response.json()) as { success: boolean; results?: SearchResults; error?: string };

            if (data.success) {
                setSearch({ query, results: data.results ?? {} });
                toast.success('Search completed');
            } else {
                toast.error('Search failed', {
                    description: data.error || 'Unable to complete the search. Please try again.',
                });
            }
        } catch {
            toast.error('Search failed', {
                description: 'Unable to complete the search. Please try again.',
            });
        } finally {
            setIsSearching(false);
        }
    }, [searchQuery]);

    const handleRefresh = useCallback(() => {
        const failed = () => {
            toast.error('Unable to refresh blockchain data.');
            return false;
        };

        router.reload({
            only: ['snapshot'],
            onStart: () => setIsRefreshing(true),
            onSuccess: ({ props }) => {
                const snapshot = props.snapshot as BlockchainExplorerData | undefined;
                if (snapshot?.overview && !snapshot.error) {
                    toast.success('Data refreshed');
                } else {
                    toast.error(snapshot?.error ?? 'Unable to refresh blockchain data.');
                }
            },
            onError: failed,
            onHttpException: failed,
            onNetworkError: failed,
            onFinish: () => setIsRefreshing(false),
        });
    }, []);

    const toggleBlockExpansion = useCallback((hash: string) => {
        setExpandedBlocks((current) => {
            const next = new Set(current);
            if (next.has(hash)) {
                next.delete(hash);
            } else {
                next.add(hash);
            }
            return next;
        });
    }, []);

    const togglePeerExpansion = useCallback((id: number) => {
        setExpandedPeers((current) => {
            const next = new Set(current);
            if (next.has(id)) {
                next.delete(id);
            } else {
                next.add(id);
            }
            return next;
        });
    }, []);

    return {
        searchQuery,
        setSearchQuery,
        selectedTab,
        setSelectedTab,
        isRefreshing,
        autoRefresh,
        setAutoRefresh,
        isSearching,
        search,
        expandedBlocks,
        expandedPeers,
        handleSearch,
        handleRefresh,
        clearSearchResults,
        toggleBlockExpansion,
        togglePeerExpansion,
    };
}
