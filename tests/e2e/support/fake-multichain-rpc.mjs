import { createServer } from 'node:http';

const host = '127.0.0.1';
const port = Number(process.env.E2E_RPC_PORT ?? 4876);

let transactionCounter = 0;
const streams = new Map();

function nextTxid() {
    transactionCounter += 1;
    return transactionCounter.toString(16).padStart(64, '0');
}

function addStreamItem(stream, key, data, txid, vout) {
    if (!streams.has(stream)) {
        streams.set(stream, []);
    }

    const item = {
        publisher: '1FakePublisherAddress000000000000000000',
        key: String(key),
        data,
        txid,
        vout,
        blocktime: Math.floor(Date.now() / 1000),
        confirmations: 1,
    };

    streams.get(stream).push(item);
    return item;
}

function streamItems(stream) {
    return streams.get(stream) ?? [];
}

function listNewestFirst(stream) {
    return [...streamItems(stream)].reverse();
}

function rpcResult(method, params) {
    switch (method) {
        case 'publish': {
            const [stream, key, data] = params;
            const txid = nextTxid();
            addStreamItem(stream, key, data, txid, 0);
            return txid;
        }
        case 'publishmulti': {
            const [stream, items] = params;
            const txid = nextTxid();
            for (const [index, item] of (items ?? []).entries()) {
                addStreamItem(item.for ?? stream, item.key, item.data, txid, index);
            }
            return txid;
        }
        case 'liststreamkeyitems': {
            const [stream, key, _verbose, count = 10, start = 0] = params;
            const matching = listNewestFirst(stream).filter((item) => item.key === key);
            const offset = Math.max(0, Number(start) || 0);
            const limit = Number(count) > 0 ? Number(count) : matching.length;
            return matching.slice(offset, offset + limit);
        }
        case 'liststreamitems': {
            const [stream, _verbose, count = 10, start = 0] = params;
            const matching = listNewestFirst(stream);
            const offset = Math.max(0, Number(start) || 0);
            const limit = Number(count) > 0 ? Number(count) : matching.length;
            return matching.slice(offset, offset + limit);
        }
        case 'getstreamitem': {
            const [stream, txid] = params;
            const matching = streamItems(stream).filter((item) => item.txid === txid);
            return matching.find((item) => typeof item.data === 'string') ?? matching[0] ?? null;
        }
        case 'gettxoutdata': {
            const [txid, vout] = params;
            for (const items of streams.values()) {
                const item = items.find((candidate) => candidate.txid === txid && candidate.vout === Number(vout ?? 0));
                if (item) {
                    return typeof item.data === 'string' ? item.data : '';
                }
            }
            return '';
        }
        case 'getinfo':
            return {
                version: '2.3.1',
                nodeversion: '2.3.1',
                chainname: 'procuchain',
                blocks: 1,
                headers: 1,
                connections: 1,
            };
        case 'getblockchaininfo':
            return {
                chain: 'procuchain',
                blocks: 1,
                headers: 1,
                bestblockhash: nextTxid(),
                difficulty: 1,
            };
        case 'getnetworkinfo':
            return {
                version: 2030100,
                subversion: '/MultiChain:2.3.1/',
                connections: 1,
                relayfee: 0.00001,
            };
        case 'getpeerinfo':
        case 'liststreamfilters':
        case 'listtxfilters':
        case 'getaddresses':
        case 'listaddresses':
            return [];
        case 'liststreams':
            return [...streams.keys()].map((name) => ({
                name,
                createtxid: nextTxid(),
                streamref: name,
                open: true,
                subscribed: true,
                keys: true,
                publisher: '1FakePublisherAddress000000000000000000',
            }));
        case 'validateaddress':
            return { isvalid: true, address: params[0], ismine: true };
        case 'getnewaddress':
            return '1FakeGeneratedAddress000000000000000';
        case 'subscribe':
        case 'create':
        case 'grant':
        case 'approvefrom':
            return null;
        default:
            return null;
    }
}

const server = createServer(async (request, response) => {
    if (request.method === 'GET' && (request.url === '/health' || request.url === '/')) {
        response.writeHead(200, { 'content-type': 'application/json' });
        response.end(JSON.stringify({ status: 'ok', streams: streams.size }));
        return;
    }

    if (request.method !== 'POST') {
        response.writeHead(405, { 'content-type': 'application/json' });
        response.end(JSON.stringify({ error: 'Method not allowed' }));
        return;
    }

    let body = '';
    for await (const chunk of request) {
        body += chunk;
    }

    let id = null;
    try {
        const payload = JSON.parse(body || '{}');
        id = payload.id ?? null;
        const result = rpcResult(payload.method, payload.params ?? []);
        response.writeHead(200, { 'content-type': 'application/json' });
        response.end(JSON.stringify({ id, result, error: null }));
    } catch (error) {
        response.writeHead(200, { 'content-type': 'application/json' });
        response.end(
            JSON.stringify({
                id,
                result: null,
                error: { code: -32603, message: error instanceof Error ? error.message : String(error) },
            }),
        );
    }
});

function shutdown() {
    server.close(() => process.exit(0));
}

process.on('SIGINT', shutdown);
process.on('SIGTERM', shutdown);

server.listen(port, host);
