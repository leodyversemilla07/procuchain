import Footer from '@/components/footer';
import Header from '@/components/header';
import { Button } from '@/components/ui/button';
import { Form, Head, Link, usePage } from '@inertiajs/react';
import { ShieldCheck, Wallet } from 'lucide-react';

import type { SharedData } from '@/types';

export default function Dashboard() {
    const { auth } = usePage<SharedData>().props;
    const user = auth.user;
    const role = auth.role
        ?.split('_')
        .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
        .join(' ');

    return (
        <>
            <Head title="Dashboard" />
            <div className="bg-background flex min-h-screen flex-col">
                <Header />
                <main className="container mx-auto w-full max-w-5xl flex-1 px-4 py-12 sm:px-12 lg:px-16">
                    <div className="mb-8 flex flex-col justify-between gap-4 sm:flex-row sm:items-center">
                        <div>
                            <p className="text-muted-foreground text-sm">ProcuChain workspace</p>
                            <h1 className="mt-1 text-3xl font-semibold">Welcome back, {user?.name}</h1>
                        </div>
                        <Form action="/logout" method="post">
                            <Button type="submit" variant="outline">
                                Sign out
                            </Button>
                        </Form>
                    </div>

                    <section className="grid gap-4 sm:grid-cols-2">
                        <div className="bg-card border-border rounded-xl border p-6">
                            <div className="mb-4 flex items-center gap-2">
                                <ShieldCheck className="text-primary h-5 w-5" />
                                <h2 className="font-medium">Account</h2>
                            </div>
                            <dl className="space-y-3 text-sm">
                                <div>
                                    <dt className="text-muted-foreground">Email</dt>
                                    <dd className="mt-1 font-medium">{user?.email}</dd>
                                </div>
                                <div>
                                    <dt className="text-muted-foreground">Role</dt>
                                    <dd className="mt-1 font-medium">{role || 'Member'}</dd>
                                </div>
                            </dl>
                        </div>

                        <div className="bg-card border-border rounded-xl border p-6">
                            <div className="mb-4 flex items-center gap-2">
                                <Wallet className="text-primary h-5 w-5" />
                                <h2 className="font-medium">Blockchain address</h2>
                            </div>
                            {user?.blockchain_address ? (
                                <p className="text-muted-foreground text-sm break-all">{user.blockchain_address}</p>
                            ) : (
                                <p className="text-muted-foreground text-sm">No address is linked to this account.</p>
                            )}
                        </div>
                    </section>

                    {auth.role === 'admin' && (
                        <section className="mt-6 rounded-xl border p-6">
                            <h2 className="font-medium">Administration</h2>
                            <p className="text-muted-foreground mt-1 text-sm">
                                Manage procurement workflow stages and document requirements.
                            </p>
                            <div className="mt-4 flex flex-wrap gap-3">
                                <Link
                                    href="/admin/workflow-config"
                                    className="text-primary text-sm font-medium hover:underline"
                                >
                                    Workflow configuration
                                </Link>
                                <Link
                                    href="/admin/stage-documents"
                                    className="text-primary text-sm font-medium hover:underline"
                                >
                                    Stage documents
                                </Link>
                            </div>
                        </section>
                    )}
                </main>
                <Footer />
            </div>
        </>
    );
}
