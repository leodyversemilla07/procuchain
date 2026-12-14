import { describe, expect, it } from 'vite-plus/test';
import { nodeAppearance, nodePositions, orderNodeIds, topologyKind } from '@/lib/network-topology';

describe('topologyKind', () => {
    it('calls a single node a single node', () => {
        expect(topologyKind(0)).toBe('single');
        expect(topologyKind(1)).toBe('single');
    });

    it('calls two nodes a pair', () => {
        expect(topologyKind(2)).toBe('pair');
    });

    it('calls three or more nodes a mesh', () => {
        expect(topologyKind(3)).toBe('mesh');
        expect(topologyKind(5)).toBe('mesh');
    });
});

describe('nodeAppearance', () => {
    it('keeps the appearance of the well-known roles', () => {
        expect(nodeAppearance('admin').label).toBe('ADMIN');
        expect(nodeAppearance('bac-secretariat').label).toBe('SEC');
        expect(nodeAppearance('bac-chairman').label).toBe('CHAIR');
        expect(nodeAppearance('hope').label).toBe('HOPE');
    });

    it('gives every other node its own stable appearance', () => {
        const first = nodeAppearance('node-1');
        const second = nodeAppearance('node-2');

        expect(first.id).toBe('node-1');
        expect(first.label).not.toBe('');
        expect(first).toEqual(nodeAppearance('node-1'));
        expect(first.rgb).not.toBe(second.rgb);
    });

    it('shortens a long node id', () => {
        expect(nodeAppearance('a-very-long-node-id').label.length).toBeLessThanOrEqual(8);
    });
});

describe('orderNodeIds', () => {
    it('keeps the well-known roles in their order', () => {
        expect(orderNodeIds(['hope', 'admin', 'bac-secretariat'])).toEqual(['admin', 'bac-secretariat', 'hope']);
    });

    it('keeps the other nodes in the order of the configuration', () => {
        expect(orderNodeIds(['node-1', 'admin', 'node-2'])).toEqual(['admin', 'node-1', 'node-2']);
    });
});

describe('nodePositions', () => {
    it('has no position without a node', () => {
        expect(nodePositions([], 800, 400)).toEqual({});
    });

    it('puts a single node in the middle', () => {
        expect(nodePositions(['local'], 800, 400)).toEqual({ local: { x: 400, y: 200 } });
    });

    it('puts two nodes on opposite sides', () => {
        const positions = nodePositions(['a', 'b'], 800, 400);

        expect(Object.keys(positions)).toHaveLength(2);
        expect(positions.a.x).not.toBe(positions.b.x);
        expect(positions.a.y).toBe(positions.b.y);
    });

    it('places every node of a five node mesh', () => {
        const positions = nodePositions(['a', 'b', 'c', 'd', 'e'], 800, 400);

        expect(Object.keys(positions)).toHaveLength(5);
        expect(new Set(Object.values(positions).map((position) => Math.round(position.x))).size).toBe(5);
    });

    it('places three nodes of a mesh', () => {
        const positions = nodePositions(['a', 'b', 'c'], 800, 400);

        expect(Object.keys(positions)).toHaveLength(3);
    });
});
