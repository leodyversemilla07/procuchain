import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AppLayout from '@/layouts/app-layout';
import { type BreadcrumbItem } from '@/types';
import { Head, router, useForm } from '@inertiajs/react';
import { RotateCcw, Shield, Unlock } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';

interface LockedAccount {
    id: number;
    name: string;
    email: string;
    role: string | null;
    is_currently_locked: boolean;
    locked_at: string | null;
    lock_expires_at: string | null;
    failed_login_attempts: number;
    last_failed_login_at: string | null;
    locked_reason: string | null;
}

const breadcrumbs: BreadcrumbItem[] = [
    { title: 'Admin Dashboard', href: '/admin/dashboard' },
    { title: 'Locked Accounts', href: '/admin/accounts/locked' },
];

function AccountActions({ account }: { account: LockedAccount }) {
    const { post, processing } = useForm({});

    const act = (action: 'unlock' | 'reset-attempts') => {
        post(`/admin/accounts/${account.id}/${action}`, {
            preserveScroll: true,
            onSuccess: () => toast.success(action === 'unlock' ? 'Account unlocked.' : 'Failed attempts reset.'),
        });
    };

    return (
        <div className="flex gap-2">
            {account.is_currently_locked && (
                <Button size="sm" variant="outline" disabled={processing} onClick={() => act('unlock')}>
                    <Unlock /> Unlock
                </Button>
            )}
            <Button size="sm" variant="ghost" disabled={processing} onClick={() => act('reset-attempts')}>
                <RotateCcw /> Reset attempts
            </Button>
        </div>
    );
}

export default function LockedAccounts({ lockedAccounts }: { lockedAccounts: LockedAccount[] }) {
    const [selected, setSelected] = useState<number[]>([]);
    const [processing, setProcessing] = useState(false);

    const bulkAction = (action: 'bulk-unlock' | 'bulk-reset-attempts') => {
        setProcessing(true);
        router.post(
            `/admin/accounts/${action}`,
            { account_ids: selected },
            {
                preserveScroll: true,
                onFinish: () => setProcessing(false),
                onSuccess: () => {
                    setSelected([]);
                    toast.success(
                        action === 'bulk-unlock' ? 'Selected accounts unlocked.' : 'Selected attempts reset.',
                    );
                },
            },
        );
    };

    return (
        <AppLayout breadcrumbs={breadcrumbs}>
            <Head title="Locked accounts" />
            <div className="flex flex-col gap-6 p-4 sm:p-6">
                <header className="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h1 className="text-2xl font-semibold">Locked Accounts</h1>
                        <p className="text-muted-foreground mt-1">
                            Review accounts locked after repeated failed sign-in attempts.
                        </p>
                    </div>
                    <div className="flex gap-2">
                        <Button
                            variant="outline"
                            disabled={!selected.length || processing}
                            onClick={() => bulkAction('bulk-unlock')}
                        >
                            <Unlock /> Unlock selected
                        </Button>
                        <Button
                            variant="outline"
                            disabled={!selected.length || processing}
                            onClick={() => bulkAction('bulk-reset-attempts')}
                        >
                            <RotateCcw /> Reset selected attempts
                        </Button>
                    </div>
                </header>

                <Card>
                    <CardHeader>
                        <CardTitle className="flex items-center gap-2 text-base">
                            <Shield /> {lockedAccounts.length} locked account{lockedAccounts.length === 1 ? '' : 's'}
                        </CardTitle>
                    </CardHeader>
                    <CardContent>
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>
                                        <input
                                            type="checkbox"
                                            aria-label="Select all locked accounts"
                                            checked={
                                                lockedAccounts.length > 0 && selected.length === lockedAccounts.length
                                            }
                                            onChange={(event) =>
                                                setSelected(
                                                    event.target.checked ? lockedAccounts.map(({ id }) => id) : [],
                                                )
                                            }
                                        />
                                    </TableHead>
                                    <TableHead>User</TableHead>
                                    <TableHead>Lock status</TableHead>
                                    <TableHead>Failed attempts</TableHead>
                                    <TableHead>Locked at</TableHead>
                                    <TableHead>Expires at</TableHead>
                                    <TableHead>Reason</TableHead>
                                    <TableHead className="text-right">Actions</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {lockedAccounts.map((account) => (
                                    <TableRow key={account.id}>
                                        <TableCell>
                                            <input
                                                type="checkbox"
                                                aria-label={`Select ${account.name}`}
                                                checked={selected.includes(account.id)}
                                                onChange={(event) =>
                                                    setSelected((current) =>
                                                        event.target.checked
                                                            ? [...current, account.id]
                                                            : current.filter((id) => id !== account.id),
                                                    )
                                                }
                                            />
                                        </TableCell>
                                        <TableCell>
                                            <div className="font-medium">{account.name}</div>
                                            <div className="text-muted-foreground text-sm">{account.email}</div>
                                        </TableCell>
                                        <TableCell>
                                            <Badge variant={account.is_currently_locked ? 'destructive' : 'secondary'}>
                                                {account.is_currently_locked ? 'Active lock' : 'Expired'}
                                            </Badge>
                                        </TableCell>
                                        <TableCell>{account.failed_login_attempts}</TableCell>
                                        <TableCell>{account.locked_at ?? '—'}</TableCell>
                                        <TableCell>{account.lock_expires_at ?? 'No expiry'}</TableCell>
                                        <TableCell className="max-w-56 truncate">
                                            {account.locked_reason ?? '—'}
                                        </TableCell>
                                        <TableCell className="text-right">
                                            <AccountActions account={account} />
                                        </TableCell>
                                    </TableRow>
                                ))}
                                {lockedAccounts.length === 0 && (
                                    <TableRow>
                                        <TableCell colSpan={8} className="text-muted-foreground h-24 text-center">
                                            No locked accounts.
                                        </TableCell>
                                    </TableRow>
                                )}
                            </TableBody>
                        </Table>
                    </CardContent>
                </Card>
            </div>
        </AppLayout>
    );
}
