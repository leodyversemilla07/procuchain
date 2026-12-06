export interface NodeAppearance {
    id: string;
    label: string;
    color: string;
    rgb: string;
}

interface NodePosition {
    x: number;
    y: number;
}

/**
 * The appearance of the well-known roles of the reference deployment. Any
 * other node gets a generated appearance so that a deployment with a
 * different number of nodes still renders.
 */
const NODE_APPEARANCES: Record<string, NodeAppearance> = {
    admin: { id: 'admin', label: 'ADMIN', color: 'border-cyan-500', rgb: '6, 182, 212' },
    'bac-secretariat': { id: 'bac-secretariat', label: 'SEC', color: 'border-emerald-500', rgb: '16, 185, 129' },
    'bac-chairman': { id: 'bac-chairman', label: 'CHAIR', color: 'border-amber-500', rgb: '245, 158, 11' },
    hope: { id: 'hope', label: 'HOPE', color: 'border-violet-500', rgb: '139, 92, 246' },
};

/** The order the well-known roles keep in the topology. */
const PRESET_ORDER = Object.keys(NODE_APPEARANCES);

const FALLBACK_APPEARANCES: Omit<NodeAppearance, 'id' | 'label'>[] = [
    { color: 'border-rose-500', rgb: '244, 63, 94' },
    { color: 'border-sky-500', rgb: '14, 165, 233' },
    { color: 'border-lime-500', rgb: '132, 204, 22' },
    { color: 'border-orange-500', rgb: '249, 115, 22' },
    { color: 'border-teal-500', rgb: '20, 184, 166' },
    { color: 'border-indigo-500', rgb: '99, 102, 241' },
    { color: 'border-pink-500', rgb: '236, 72, 153' },
    { color: 'border-fuchsia-500', rgb: '217, 70, 239' },
];

function hash(value: string): number {
    let result = 0;
    for (let index = 0; index < value.length; index += 1) {
        result = (result * 31 + value.charCodeAt(index)) % 100_000;
    }
    return result;
}

function shortLabel(id: string): string {
    const label = id.replace(/[^a-zA-Z0-9]+/g, '-').replace(/^-|-$/g, '').toUpperCase();

    return label.length > 8 ? `${label.slice(0, 7)}…` : label;
}

/**
 * The appearance of a node. Well-known roles keep their color, every other
 * node gets a stable color of its own.
 */
export function nodeAppearance(id: string): NodeAppearance {
    const preset = NODE_APPEARANCES[id];
    if (preset) {
        return preset;
    }

    const fallback = FALLBACK_APPEARANCES[hash(id) % FALLBACK_APPEARANCES.length];

    return { id, label: shortLabel(id), ...fallback };
}

/**
 * The order of the nodes in the topology: the well-known roles first, every
 * other node keeps the order of the configuration.
 */
export function orderNodeIds(ids: string[]): string[] {
    const known = ids.filter((id) => PRESET_ORDER.includes(id));
    const knownInOrder = PRESET_ORDER.filter((id) => known.includes(id));
    const rest = ids.filter((id) => !PRESET_ORDER.includes(id));

    return [...knownInOrder, ...rest];
}

/**
 * The position of every node in the topology canvas. A single node sits in
 * the middle, every other node is placed on a circle.
 */
export function nodePositions(ids: string[], width: number, height: number): Record<string, NodePosition> {
    const ordered = orderNodeIds(ids);
    const positions: Record<string, NodePosition> = {};

    if (ordered.length === 0) {
        return positions;
    }

    const centerX = width / 2;
    const centerY = height / 2;

    if (ordered.length === 1) {
        positions[ordered[0]] = { x: centerX, y: centerY };

        return positions;
    }

    const radius = Math.max(100, Math.min(width, height) * 0.3);

    if (ordered.length === 2) {
        positions[ordered[0]] = { x: centerX - radius, y: centerY };
        positions[ordered[1]] = { x: centerX + radius, y: centerY };

        return positions;
    }

    ordered.forEach((id, index) => {
        const angle = (index / ordered.length) * Math.PI * 2 - Math.PI / 2;
        positions[id] = {
            x: centerX + Math.cos(angle) * radius,
            y: centerY + Math.sin(angle) * radius,
        };
    });

    return positions;
}

/**
 * The topology of the deployment: one node is a single node, two nodes are a
 * pair, and three or more nodes form a mesh.
 */
export function topologyKind(nodeCount: number): 'single' | 'pair' | 'mesh' {
    if (nodeCount <= 1) {
        return 'single';
    }
    if (nodeCount === 2) {
        return 'pair';
    }

    return 'mesh';
}
