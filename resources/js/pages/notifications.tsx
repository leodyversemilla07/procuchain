import { HeroCard } from '@/components/hero-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Item, ItemActions, ItemContent, ItemDescription, ItemMedia, ItemTitle } from '@/components/ui/item';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import AppLayout from '@/layouts/app-layout';
import { type BreadcrumbItem, type Notification, type SharedData } from '@/types';
import { Head, router, usePage, usePoll } from '@inertiajs/react';
import { AlertCircle, Bell, Check, CheckCheck, Clock, Filter, RotateCw } from 'lucide-react';
import { useEffect, useState } from 'react';
import { toast } from '@/components/ui/toast';

type Filter = 'all' | 'unread' | 'read';

interface Props extends SharedData {
    notifications: Notification[];
    next_cursor: string | null;
    has_more: boolean;
    unread_count: number;
    filter: Filter;
}

const breadcrumbs: BreadcrumbItem[] = [{ title: 'Notifications', href: '/notifications' }];

function procurementUrl(role: string | undefined, prNumber: string | undefined): string | null {
    if (!prNumber) return null;

    const paths: Record<string, string> = {
        admin: '/admin/procurements-list',
        bac_chairman: '/bac-chairman/procurements-list',
        bac_secretariat: '/bac-secretariat/procurements-list',
        hope: '/hope/procurements-list',
    };
    const path = role ? paths[role] : undefined;
    return path ? `${path}/${encodeURIComponent(prNumber)}` : `/procurements-list/${encodeURIComponent(prNumber)}`;
}

export default function Notifications() {
    const page = usePage<Props>();
    const { auth, notifications, next_cursor, has_more, unread_count, filter } = page.props;
    const [notificationItems, setNotificationItems] = useState(notifications);
    const [unreadCount, setUnreadCount] = useState(unread_count);
    const [loadingMore, setLoadingMore] = useState(false);
    const [refreshing, setRefreshing] = useState(false);
    const role = auth?.user?.role;
    const queryString = page.url.split('?')[1]?.split('#')[0] ?? '';
    const hasCursor = new URLSearchParams(queryString).has('cursor');
    const { start, stop } = usePoll(
        30_000,
        { only: ['notifications', 'unread_count'] },
        { autoStart: false, keepAlive: false },
    );

    useEffect(() => setNotificationItems(notifications), [notifications]);
    useEffect(() => setUnreadCount(unread_count), [unread_count]);
    useEffect(() => {
        if (hasCursor) {
            stop();
        } else {
            start();
        }
        return () => stop();
    }, [hasCursor, start, stop]);

    const applyFilter = (value: string | null) => {
        if (!value) return;
        router.get('/notifications', { filter: value }, { preserveState: true, preserveScroll: true, replace: true });
    };

    const refreshFirstPage = () => {
        router.get(
            '/notifications',
            { filter },
            {
                only: ['notifications', 'next_cursor', 'has_more', 'unread_count'],
                preserveState: true,
                preserveScroll: true,
                replace: true,
            },
        );
    };

    const markAsRead = (id: number, onSuccess?: () => void) => {
        const previousNotifications = notificationItems;
        const previousUnreadCount = unreadCount;
        setNotificationItems((current) =>
            current.map((notification) =>
                notification.id === id ? { ...notification, read_at: new Date().toISOString() } : notification,
            ),
        );
        setUnreadCount((current) => Math.max(0, current - 1));

        router.post(
            `/notifications/${id}/mark-as-read`,
            {},
            {
                preserveScroll: true,
                only: ['notifications', 'unread_count', 'status', 'error'],
                onSuccess: () => {
                    toast.add({ type: 'success', title: 'Notification marked as read' });
                    if (onSuccess) {
                        onSuccess();
                    } else {
                        refreshFirstPage();
                    }
                },
                onError: () => {
                    setNotificationItems(previousNotifications);
                    setUnreadCount(previousUnreadCount);
                    toast.add({ type: 'error', title: 'Failed to mark notification as read' });
                },
            },
        );
    };

    const markAllAsRead = () => {
        const previousNotifications = notificationItems;
        const previousUnreadCount = unreadCount;
        const readAt = new Date().toISOString();
        setNotificationItems((current) =>
            current.map((notification) => ({ ...notification, read_at: notification.read_at ?? readAt })),
        );
        setUnreadCount(0);

        router.post(
            '/notifications/mark-all-as-read',
            {},
            {
                preserveScroll: true,
                only: ['notifications', 'unread_count', 'status', 'error'],
                onSuccess: () => {
                    toast.add({ type: 'success', title: 'All notifications marked as read' });
                    refreshFirstPage();
                },
                onError: () => {
                    setNotificationItems(previousNotifications);
                    setUnreadCount(previousUnreadCount);
                    toast.add({ type: 'error', title: 'Failed to mark notifications as read' });
                },
            },
        );
    };

    const loadMore = () => {
        if (!next_cursor || loadingMore) return;
        setLoadingMore(true);
        router.get(
            '/notifications',
            { filter, cursor: next_cursor },
            {
                only: ['notifications', 'next_cursor', 'has_more'],
                preserveState: true,
                preserveScroll: true,
                onFinish: () => setLoadingMore(false),
            },
        );
    };

    const refresh = () => {
        setRefreshing(true);
        router.get(
            '/notifications',
            { filter },
            {
                only: ['notifications', 'next_cursor', 'has_more', 'unread_count'],
                preserveState: true,
                preserveScroll: true,
                replace: true,
                onFinish: () => setRefreshing(false),
            },
        );
    };

    const openNotification = (notification: Notification) => {
        const target = procurementUrl(role, notification.data.pr_number);
        if (!target) return;
        if (notification.read_at) {
            router.visit(target);
        } else {
            markAsRead(notification.id, () => router.visit(target));
        }
    };

    return (
        <AppLayout breadcrumbs={breadcrumbs}>
            <Head title="Notifications" />
            <div className="from-background to-muted/20 flex h-full flex-1 flex-col gap-4 rounded-xl bg-linear-to-b p-4 sm:gap-6 sm:p-6">
                <HeroCard
                    icon={Bell}
                    title="Notifications"
                    description="Stay updated with your procurement activities and updates."
                    actions={
                        <div className="flex flex-wrap items-center gap-2">
                            <Select
                                items={{ all: 'All', unread: 'Unread', read: 'Read' }}
                                value={filter}
                                onValueChange={applyFilter}
                            >
                                <SelectTrigger className="w-36" aria-label="Filter notifications">
                                    <Filter data-icon="inline-start" />
                                    <SelectValue placeholder="Filter notifications" />
                                </SelectTrigger>
                                <SelectContent>
                                    <SelectGroup>
                                        <SelectItem value="all">All</SelectItem>
                                        <SelectItem value="unread">Unread</SelectItem>
                                        <SelectItem value="read">Read</SelectItem>
                                    </SelectGroup>
                                </SelectContent>
                            </Select>
                            <Button variant="outline" size="icon" onClick={refresh} aria-label="Refresh notifications">
                                <RotateCw className={refreshing ? 'animate-spin' : ''} />
                            </Button>
                            {unreadCount > 0 && (
                                <Button variant="outline" onClick={markAllAsRead}>
                                    <CheckCheck data-icon="inline-start" />
                                    Mark all as read
                                </Button>
                            )}
                        </div>
                    }
                />

                <div className="flex items-center gap-2 text-sm text-muted-foreground">
                    <AlertCircle className="size-4" />
                    <span>{unreadCount} unread</span>
                </div>

                <Card className="overflow-hidden">
                    <CardContent className="p-0">
                        {notificationItems.length === 0 ? (
                            <Empty className="py-16">
                                <EmptyMedia>
                                    <Bell />
                                </EmptyMedia>
                                <EmptyHeader>
                                    <EmptyTitle>No notifications</EmptyTitle>
                                    <EmptyDescription>You're all caught up!</EmptyDescription>
                                </EmptyHeader>
                            </Empty>
                        ) : (
                            <div className="divide-y">
                                {notificationItems.map((notification) => (
                                    <Item
                                        key={notification.id}
                                        variant="outline"
                                        className={`group cursor-pointer rounded-none border-0 border-b p-4 sm:p-6 ${
                                            notification.read_at ? '' : 'bg-primary/5'
                                        }`}
                                        onClick={() => openNotification(notification)}
                                    >
                                        <ItemMedia>
                                            {notification.type === 'success' ? (
                                                <CheckCheck />
                                            ) : notification.type === 'warning' ? (
                                                <AlertCircle />
                                            ) : (
                                                <Clock />
                                            )}
                                        </ItemMedia>
                                        <ItemContent>
                                            <div className="mb-1 flex flex-wrap items-center gap-2">
                                                <ItemTitle>
                                                    {notification.data.title ??
                                                        notification.data.procurement_title ??
                                                        'Procurement update'}
                                                </ItemTitle>
                                                <Badge variant={notification.read_at ? 'secondary' : 'default'}>
                                                    {notification.read_at ? notification.type : 'Unread'}
                                                </Badge>
                                            </div>
                                            <ItemDescription>
                                                {notification.data.message ??
                                                    `${notification.data.stage_identifier ?? 'Procurement'} update`}
                                            </ItemDescription>
                                            <p className="mt-2 text-xs text-muted-foreground">
                                                {new Date(notification.created_at).toLocaleString()}
                                            </p>
                                        </ItemContent>
                                        {!notification.read_at && (
                                            <ItemActions>
                                                <Button
                                                    variant="ghost"
                                                    size="sm"
                                                    onClick={(event) => {
                                                        event.stopPropagation();
                                                        markAsRead(notification.id);
                                                    }}
                                                    aria-label="Mark notification as read"
                                                >
                                                    <Check data-icon="inline-start" />
                                                    <span className="hidden sm:inline">Mark as read</span>
                                                </Button>
                                            </ItemActions>
                                        )}
                                    </Item>
                                ))}
                            </div>
                        )}
                        {has_more && (
                            <div className="border-t p-4 text-center">
                                <Button variant="outline" onClick={loadMore} disabled={loadingMore}>
                                    {loadingMore ? 'Loading…' : 'Load more notifications'}
                                </Button>
                            </div>
                        )}
                    </CardContent>
                </Card>
            </div>
        </AppLayout>
    );
}
