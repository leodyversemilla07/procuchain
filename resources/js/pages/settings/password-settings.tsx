import HeadingSmall from '@/components/heading-small';
import InputError from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import AppLayout from '@/layouts/app-layout';
import SettingsLayout from '@/layouts/settings/layout';
import { type BreadcrumbItem } from '@/types';
import { Head, useForm } from '@inertiajs/react';

const breadcrumbs: BreadcrumbItem[] = [{ title: 'Password settings', href: '/settings/password' }];

export default function PasswordSettings() {
    const { data, setData, put, errors, processing, recentlySuccessful, reset } = useForm({
        current_password: '',
        password: '',
        password_confirmation: '',
    });
    const {
        data: logoutData,
        setData: setLogoutData,
        post: logoutOtherDevices,
        errors: logoutErrors,
        processing: logoutProcessing,
        recentlySuccessful: loggedOutOtherDevices,
        reset: resetLogout,
    } = useForm({ password: '' });

    return (
        <AppLayout breadcrumbs={breadcrumbs}>
            <Head title="Password settings" />
            <SettingsLayout>
                <section className="flex flex-col gap-6">
                    <HeadingSmall
                        title="Update password"
                        description="Use a strong password to protect your account."
                    />

                    <form
                        onSubmit={(event) => {
                            event.preventDefault();
                            put('/settings/password', {
                                preserveScroll: true,
                                onSuccess: () => reset(),
                            });
                        }}
                        className="flex flex-col gap-5"
                    >
                        <div className="grid gap-2">
                            <Label htmlFor="current-password">Current password</Label>
                            <Input
                                id="current-password"
                                type="password"
                                autoComplete="current-password"
                                value={data.current_password}
                                onChange={(event) => setData('current_password', event.target.value)}
                            />
                            <InputError message={errors.current_password} />
                        </div>

                        <div className="grid gap-2">
                            <Label htmlFor="password">New password</Label>
                            <Input
                                id="password"
                                type="password"
                                autoComplete="new-password"
                                value={data.password}
                                onChange={(event) => setData('password', event.target.value)}
                            />
                            <InputError message={errors.password} />
                        </div>

                        <div className="grid gap-2">
                            <Label htmlFor="password-confirmation">Confirm new password</Label>
                            <Input
                                id="password-confirmation"
                                type="password"
                                autoComplete="new-password"
                                value={data.password_confirmation}
                                onChange={(event) => setData('password_confirmation', event.target.value)}
                            />
                            <InputError message={errors.password_confirmation} />
                        </div>

                        <div className="flex items-center gap-4">
                            <Button disabled={processing}>Save password</Button>
                            {recentlySuccessful && <span className="text-muted-foreground text-sm">Saved</span>}
                        </div>
                    </form>
                </section>

                <section className="flex flex-col gap-6">
                    <HeadingSmall
                        title="Log out other devices"
                        description="End any other sessions currently signed in to your account."
                    />

                    <form
                        onSubmit={(event) => {
                            event.preventDefault();
                            logoutOtherDevices('/user/logout-other-devices', {
                                preserveScroll: true,
                                onSuccess: () => resetLogout(),
                            });
                        }}
                        className="flex flex-col gap-5"
                    >
                        <div className="grid gap-2">
                            <Label htmlFor="logout-other-devices-password">Current password</Label>
                            <Input
                                id="logout-other-devices-password"
                                type="password"
                                autoComplete="current-password"
                                value={logoutData.password}
                                onChange={(event) => setLogoutData('password', event.target.value)}
                            />
                            <InputError message={logoutErrors.password} />
                        </div>

                        <div className="flex items-center gap-4">
                            <Button variant="outline" disabled={logoutProcessing}>
                                Log out other devices
                            </Button>
                            {loggedOutOtherDevices && <span className="text-muted-foreground text-sm">Done</span>}
                        </div>
                    </form>
                </section>
            </SettingsLayout>
        </AppLayout>
    );
}
