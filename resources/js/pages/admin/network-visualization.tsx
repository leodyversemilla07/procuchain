import { NetworkVisualization } from '@/components/admin/blockchain-explorer/network-visualization';
import { HeroCard } from '@/components/hero-card';
import { Badge } from '@/components/ui/badge';
import AppLayout from '@/layouts/app-layout';
import { Head, router, usePoll } from '@inertiajs/react';
import { Share2 } from 'lucide-react';
import { useCallback, useState } from 'react';
import { toast } from 'sonner';

interface NodeConfig {
    id: string;
    name: string;
    role: string;
    ip: string;
    p2p_port: number;
    rpc_port: number;
    blocks: number;
    connected: boolean;
    peers: number;
    lastSeen: number;
    subver: string;
}

interface ConnectionData {
    id: string;
    from: string;
    to: string;
    status: 'active' | 'inactive';
    bytes_sent: number;
    bytes_recv: number;
    ping_time: number;
    connected_since: number;
    subver: string;
}

interface OverviewData {
    blocks: number;
    connected_nodes: number;
    total_nodes: number;
    total_peers: number;
    chain_name: string;
    version: string;
    all_connected: boolean;
}

interface NetworkVisualizationPageProps {
    nodes: NodeConfig[];
    connections: ConnectionData[];
    overview: OverviewData;
}

export default function NetworkVisualizationPage({ nodes, connections, overview }: NetworkVisualizationPageProps) {
    const [isRefreshing, setIsRefreshing] = useState(false);

    usePoll(15000, { only: ['nodes', 'connections', 'overview'] }, { autoStart: true, keepAlive: true });

    const handleRefresh = useCallback(() => {
        setIsRefreshing(true);
        router.reload({
            only: ['nodes', 'connections', 'overview'],
            onFinish: () => {
                setIsRefreshing(false);
                toast.success('Network refreshed');
            },
        });
    }, []);

    const nodeInfos = nodes.map((node) => ({
        name: `procuchain-${node.id}`,
        ip: node.ip,
        p2pPort: node.p2p_port,
        rpcPort: node.rpc_port,
        role: node.name,
        blocks: node.blocks,
        connected: node.connected,
        peers: node.peers,
        lastSeen: node.lastSeen,
        subver: node.subver,
    }));

    const connectionLines = connections.map((connection) => ({
        from: `procuchain-${connection.from}`,
        to: `procuchain-${connection.to}`,
        status: connection.status,
        bytesSent: connection.bytes_sent,
        bytesRecv: connection.bytes_recv,
        pingTime: connection.ping_time > 0 ? connection.ping_time : undefined,
    }));

    return (
        <AppLayout
            breadcrumbs={[
                { title: 'Admin', href: '/admin/dashboard' },
                { title: 'Blockchain Network', href: '/admin/network' },
            ]}
        >
            <Head title="Blockchain Network" />
            <div className="flex h-full flex-1 flex-col gap-4 p-4 sm:gap-6 sm:p-6">
                <HeroCard
                    icon={Share2}
                    title="Blockchain Network"
                    description={`Full mesh topology — ${overview.total_nodes} decentralized MultiChain nodes, actively replicating every transaction.`}
                    actions={
                        <div className="flex items-center gap-4">
                            <div className="flex items-center gap-2">
                                <div
                                    className={`h-3 w-3 rounded-full ${overview.all_connected ? 'bg-primary animate-pulse' : 'bg-secondary'}`}
                                />
                                <span className="text-sm font-medium">
                                    {overview.all_connected ? 'All Nodes Connected' : 'Partial Network'}
                                </span>
                            </div>
                            <Badge variant="secondary" className="font-mono">
                                Block #{overview.blocks}
                            </Badge>
                            <Badge className="gap-1">
                                <Share2 />
                                {overview.connected_nodes}/{overview.total_nodes} Replicated
                            </Badge>
                        </div>
                    }
                />

                <NetworkVisualization
                    nodes={nodeInfos}
                    connections={connectionLines}
                    onRefresh={handleRefresh}
                    isRefreshing={isRefreshing}
                />
            </div>
        </AppLayout>
    );
}
