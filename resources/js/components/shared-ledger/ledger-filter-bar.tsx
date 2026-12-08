import { Button } from '@/components/ui/button';
import { Calendar } from '@/components/ui/calendar';
import { Card, CardContent, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import {
    Select,
    SelectContent,
    SelectGroup,
    SelectItem,
    SelectLabel,
    SelectTrigger,
    SelectValue,
} from '@/components/ui/select';
import { cn } from 'cn';
import type { LedgerEntry, NodeOption, StreamOption } from '@/types/blockchain';
import { format } from 'date-fns';
import { ArrowDownUp, CalendarIcon, Download, FilterX } from 'lucide-react';
import { type DateRange } from 'react-day-picker';
import { STREAM_CONFIG } from './stream-config';

const NODE_STATUS_LABELS = {
    reachable: 'Reachable',
    unreachable: 'Unreachable',
    purged: 'Purged',
} as const;

interface LedgerFilterBarProps {
    available_streams: StreamOption[];
    available_nodes: NodeOption[];
    entries: LedgerEntry[];
    buildQuery: (overrides?: Record<string, string | undefined>) => Record<string, string>;
    navigate: (query: Record<string, string>) => void;
    isFiltering: boolean;
    prNumber: string;
    setPrNumber: (value: string) => void;
    stream: string;
    node: string;
    dateRange: DateRange | undefined;
    setDateRange: (value: DateRange | undefined) => void;
    hasActiveFilters: boolean;
    clearFilters: () => void;
}

export function LedgerFilterBar({
    prNumber,
    setPrNumber,
    stream,
    node,
    dateRange,
    setDateRange,
    available_streams,
    available_nodes,
    entries,
    buildQuery,
    navigate,
    isFiltering,
    hasActiveFilters,
    clearFilters,
}: LedgerFilterBarProps) {
    const nodeOptions = [
        ...(available_nodes.length > 1 ? [{ value: 'all', label: 'All configured nodes' }] : []),
        ...available_nodes.map(({ id, name, status }) => ({
            value: id,
            label: status === 'not_checked' ? name : `${name} · ${NODE_STATUS_LABELS[status]}`,
        })),
    ];
    const streamOptions = [{ value: 'all', label: 'All streams' }, ...available_streams];
    if (!streamOptions.some((option) => option.value === stream)) {
        streamOptions.push({ value: stream, label: STREAM_CONFIG[stream]?.label ?? stream });
    }

    const handleExport = (entries: LedgerEntry[]) => {
        const headers = [
            'Timestamp',
            'Stream',
            'PR Number',
            'Action',
            'Summary',
            'Actor',
            'TX ID',
            'Procurement Title',
        ];
        const rows = entries.map((e) => [
            e.formatted_timestamp,
            e.stream_display,
            e.pr_number,
            e.action,
            e.summary,
            e.actor_address,
            e.txid,
            e.procurement_title ?? '',
        ]);

        const csv = [headers.join(','), ...rows.map((r) => r.map((v) => `"${v.replace(/"/g, '""')}"`).join(','))].join(
            '\n',
        );
        const blob = new Blob([csv], { type: 'text/csv' });
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = `shared-ledger-${format(new Date(), 'yyyy-MM-dd')}.csv`;
        a.click();
        URL.revokeObjectURL(url);
    };

    return (
        <Card>
            <CardHeader>
                <CardTitle className="flex items-center gap-2 text-base">
                    <ArrowDownUp />
                    Filters
                </CardTitle>
            </CardHeader>
            <CardContent>
                <FieldGroup className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                    <Field>
                        <FieldLabel htmlFor="ledger-pr-number">PR number</FieldLabel>
                        <Input
                            id="ledger-pr-number"
                            type="text"
                            placeholder="e.g. PR-2026-001"
                            value={prNumber}
                            onChange={(event) => setPrNumber(event.target.value)}
                            onKeyDown={(event) => {
                                if (event.key === 'Enter') navigate(buildQuery());
                            }}
                        />
                    </Field>
                    <Field>
                        <FieldLabel htmlFor="ledger-node">Ledger source</FieldLabel>
                        <Select
                            items={nodeOptions}
                            value={node}
                            disabled={isFiltering || available_nodes.length <= 1}
                            onValueChange={(value) => {
                                if (value && value !== node) navigate(buildQuery({ node: value }));
                            }}
                        >
                            <SelectTrigger id="ledger-node" className="w-full max-w-48">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectGroup>
                                    <SelectLabel>Nodes</SelectLabel>
                                    {nodeOptions.map((item) => (
                                        <SelectItem key={item.value} value={item.value}>
                                            {item.label}
                                        </SelectItem>
                                    ))}
                                </SelectGroup>
                            </SelectContent>
                        </Select>
                    </Field>
                    <Field>
                        <FieldLabel htmlFor="ledger-stream">Transaction stream</FieldLabel>
                        <Select
                            items={streamOptions}
                            value={stream}
                            disabled={isFiltering}
                            onValueChange={(value) => {
                                if (value && value !== stream) navigate(buildQuery({ stream: value }));
                            }}
                        >
                            <SelectTrigger id="ledger-stream" className="w-full max-w-48">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectGroup>
                                    <SelectLabel>Streams</SelectLabel>
                                    {streamOptions.map((item) => (
                                        <SelectItem key={item.value} value={item.value}>
                                            {item.label}
                                        </SelectItem>
                                    ))}
                                </SelectGroup>
                            </SelectContent>
                        </Select>
                    </Field>
                    <Field>
                        <FieldLabel htmlFor="ledger-date-range">Dates</FieldLabel>
                        <Popover>
                            <PopoverTrigger
                                render={
                                    <Button
                                        id="ledger-date-range"
                                        variant="outline"
                                        className={cn(
                                            'w-full justify-start text-left font-normal',
                                            !dateRange?.from && 'text-muted-foreground',
                                        )}
                                    />
                                }
                            >
                                <CalendarIcon data-icon="inline-start" />
                                {dateRange?.from ? (
                                    dateRange.to ? (
                                        <>
                                            {format(dateRange.from, 'MMM d, yyyy')} -{' '}
                                            {format(dateRange.to, 'MMM d, yyyy')}
                                        </>
                                    ) : (
                                        format(dateRange.from, 'MMM d, yyyy')
                                    )
                                ) : (
                                    <span>Date range</span>
                                )}
                            </PopoverTrigger>
                            <PopoverContent className="w-auto p-0" align="start">
                                <Calendar
                                    autoFocus
                                    mode="range"
                                    defaultMonth={dateRange?.from}
                                    selected={dateRange}
                                    onSelect={setDateRange}
                                    numberOfMonths={2}
                                />
                            </PopoverContent>
                        </Popover>
                    </Field>
                </FieldGroup>
            </CardContent>
            <CardFooter className="flex gap-2">
                {hasActiveFilters && (
                    <Button variant="outline" onClick={clearFilters}>
                        <FilterX data-icon="inline-start" />
                        Clear
                    </Button>
                )}
                <div className="ml-auto">
                    <Button variant="outline" onClick={() => handleExport(entries)} disabled={entries.length === 0}>
                        <Download data-icon="inline-start" />
                        Export CSV
                    </Button>
                </div>
            </CardFooter>
        </Card>
    );
}
