import HeadingSmall from '@/components/heading-small';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import AppLayout from '@/layouts/app-layout';
import SettingsLayout from '@/layouts/settings/layout';
import { type BreadcrumbItem } from '@/types';
import { Head, router } from '@inertiajs/react';
import { AlertCircle, Bell, BellOff, CheckCircle2 } from 'lucide-react';
import { useEffect, useState } from 'react';
import { toast } from '@/components/ui/toast';

const breadcrumbs: BreadcrumbItem[] = [{ title: 'Push notification settings', href: '/settings/push-notification' }];

interface PushNotificationProps {
    vapidPublicKey: string | null;
}

export default function PushNotification({ vapidPublicKey }: PushNotificationProps) {
    const [isSupported, setIsSupported] = useState(false);
    const [permission, setPermission] = useState<NotificationPermission>('default');
    const [isSubscribed, setIsSubscribed] = useState(false);
    const [isLoading, setIsLoading] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const [registration, setRegistration] = useState<ServiceWorkerRegistration | null>(null);

    useEffect(() => {
        const supported = 'serviceWorker' in navigator && 'PushManager' in window && 'Notification' in window;
        setIsSupported(supported);
        if (!supported) return;

        setPermission(Notification.permission);
        void navigator.serviceWorker
            .register('/sw.js', { scope: '/' })
            .then(async (serviceWorker) => {
                setRegistration(serviceWorker);
                setIsSubscribed(Boolean(await serviceWorker.pushManager.getSubscription()));
            })
            .catch((cause: unknown) => {
                const message = cause instanceof Error ? cause.message : 'Failed to register the service worker.';
                setError(message);
            });
    }, []);

    const requestPermission = async (): Promise<boolean> => {
        if (!isSupported) return false;

        const result = await Notification.requestPermission();
        setPermission(result);
        if (result !== 'granted') setError('Notification permission was denied.');
        else setError(null);
        return result === 'granted';
    };

    const subscribe = async () => {
        if (!registration || !vapidPublicKey) {
            setError(
                !vapidPublicKey
                    ? 'Push notifications are not configured on this server.'
                    : 'The service worker is not ready.',
            );
            return;
        }

        setIsLoading(true);
        setError(null);
        try {
            if (permission !== 'granted' && !(await requestPermission())) {
                setIsLoading(false);
                return;
            }

            const subscription = await registration.pushManager.subscribe({
                userVisibleOnly: true,
                applicationServerKey: urlBase64ToUint8Array(vapidPublicKey) as unknown as BufferSource,
            });
            const p256dh = subscription.getKey('p256dh');
            const auth = subscription.getKey('auth');
            if (!p256dh || !auth) throw new Error('The browser returned an incomplete push subscription.');

            router.post(
                '/settings/push-notification/subscribe',
                {
                    endpoint: subscription.endpoint,
                    keys: { p256dh: arrayBufferToBase64(p256dh), auth: arrayBufferToBase64(auth) },
                    contentEncoding: 'aesgcm',
                },
                {
                    preserveState: true,
                    onSuccess: () => {
                        setIsSubscribed(true);
                        toast.add({ type: 'success', title: 'Push notifications enabled.' });
                    },
                    onError: (errors) => {
                        setError(Object.values(errors).flat().join(', '));
                        toast.add({ type: 'error', title: 'Failed to save the push subscription.' });
                    },
                    onFinish: () => setIsLoading(false),
                },
            );
        } catch (cause) {
            const message = cause instanceof Error ? cause.message : 'Failed to subscribe to push notifications.';
            setError(message);
            toast.add({ type: 'error', title: message });
            setIsLoading(false);
        }
    };

    const unsubscribe = async () => {
        if (!registration) return;

        setIsLoading(true);
        setError(null);
        try {
            const subscription = await registration.pushManager.getSubscription();
            if (!subscription) {
                setIsSubscribed(false);
                setIsLoading(false);
                return;
            }

            const endpoint = subscription.endpoint;
            await subscription.unsubscribe();
            router.visit('/settings/push-notification/unsubscribe', {
                method: 'delete',
                data: { endpoint },
                preserveState: true,
                onSuccess: () => {
                    setIsSubscribed(false);
                    toast.add({ type: 'success', title: 'Push notifications disabled.' });
                },
                onError: (errors) => {
                    setError(Object.values(errors).flat().join(', '));
                    toast.add({ type: 'error', title: 'Failed to remove the push subscription.' });
                },
                onFinish: () => setIsLoading(false),
            });
        } catch (cause) {
            const message = cause instanceof Error ? cause.message : 'Failed to unsubscribe from push notifications.';
            setError(message);
            toast.add({ type: 'error', title: message });
            setIsLoading(false);
        }
    };

    return (
        <AppLayout breadcrumbs={breadcrumbs}>
            <Head title="Push notification settings" />
            <SettingsLayout>
                <div className="flex flex-col gap-6">
                    <HeadingSmall
                        title="Push notifications"
                        description="Manage browser notifications for procurement updates."
                    />

                    {!isSupported ? (
                        <div className="flex flex-col items-start gap-4">
                            <Badge variant="destructive">Not Supported</Badge>
                            <p className="text-muted-foreground text-sm">
                                Push notifications require a modern browser and a secure connection (HTTPS or
                                localhost).
                            </p>
                        </div>
                    ) : (
                        <div className="flex flex-col items-start gap-4">
                            <div className="flex items-center gap-2">
                                <Badge
                                    variant={
                                        isSubscribed ? 'default' : permission === 'denied' ? 'destructive' : 'secondary'
                                    }
                                >
                                    {isSubscribed
                                        ? 'Enabled'
                                        : permission === 'denied'
                                          ? 'Permission Denied'
                                          : 'Not Enabled'}
                                </Badge>
                                {isSubscribed && <CheckCircle2 className="size-4 text-primary" />}
                            </div>

                            <p className="text-muted-foreground text-sm">
                                {isSubscribed
                                    ? 'This browser is subscribed to procurement and system notifications.'
                                    : 'Enable push notifications to receive procurement updates and important system alerts in this browser.'}
                            </p>

                            {!vapidPublicKey && (
                                <Alert>
                                    <AlertCircle />
                                    <AlertDescription>
                                        Push notifications are not configured on this server.
                                    </AlertDescription>
                                </Alert>
                            )}
                            {error && (
                                <Alert variant="destructive">
                                    <AlertCircle />
                                    <AlertDescription>{error}</AlertDescription>
                                </Alert>
                            )}

                            <div className="flex w-full flex-col gap-3 rounded-lg border p-4">
                                <div className="flex items-center justify-between">
                                    <span className="text-sm font-medium">Permission</span>
                                    <Badge
                                        variant={
                                            permission === 'granted'
                                                ? 'default'
                                                : permission === 'denied'
                                                  ? 'destructive'
                                                  : 'secondary'
                                        }
                                    >
                                        {permission === 'granted'
                                            ? 'Granted'
                                            : permission === 'denied'
                                              ? 'Denied'
                                              : 'Not Requested'}
                                    </Badge>
                                </div>
                                <div className="flex items-center justify-between">
                                    <span className="text-sm font-medium">Subscription</span>
                                    <Badge variant={isSubscribed ? 'default' : 'secondary'}>
                                        {isSubscribed ? 'Active' : 'Inactive'}
                                    </Badge>
                                </div>
                            </div>

                            {!isSubscribed ? (
                                <Button
                                    type="button"
                                    onClick={subscribe}
                                    disabled={isLoading || !vapidPublicKey || !registration}
                                >
                                    {isLoading ? <Spinner data-icon="inline-start" /> : <Bell />}
                                    {permission === 'default'
                                        ? 'Request Permission and Enable'
                                        : 'Enable Push Notifications'}
                                </Button>
                            ) : (
                                <Button variant="destructive" type="button" onClick={unsubscribe} disabled={isLoading}>
                                    {isLoading ? <Spinner data-icon="inline-start" /> : <BellOff />}
                                    Disable Push Notifications
                                </Button>
                            )}
                        </div>
                    )}
                </div>
            </SettingsLayout>
        </AppLayout>
    );
}

function urlBase64ToUint8Array(value: string): Uint8Array {
    const padding = '='.repeat((4 - (value.length % 4)) % 4);
    const base64 = (value + padding).replace(/-/g, '+').replace(/_/g, '/');
    const raw = window.atob(base64);
    return Uint8Array.from(raw, (character) => character.charCodeAt(0));
}

function arrayBufferToBase64(buffer: ArrayBuffer): string {
    return window.btoa(String.fromCharCode(...new Uint8Array(buffer)));
}
