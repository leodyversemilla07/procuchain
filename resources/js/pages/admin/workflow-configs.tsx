import { HeroCard } from '@/components/hero-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import AppLayout from '@/layouts/app-layout';
import { Head, Link, router } from '@inertiajs/react';
import { Edit, Eye, GitBranch, RotateCcw } from 'lucide-react';
import { toast } from '@/components/ui/toast';

interface WorkflowConfig {
    mode: string;
    display_name: string;
    description: string;
    irr_section: string;
    is_alternative_mode: boolean;
    stage_count: number;
    optional_stage_count: number;
    is_customized: boolean;
}

export default function WorkflowConfigs({ workflows }: { workflows: WorkflowConfig[] }) {
    const reset = (mode: string) =>
        router.post(
            `/admin/workflow-config/${mode}/reset`,
            {},
            {
                onSuccess: () => toast.add({ type: 'success', title: 'Workflow configuration reset to defaults' }),
                onError: () => toast.add({ type: 'error', title: 'Failed to reset workflow configuration' }),
            },
        );

    return (
        <AppLayout
            breadcrumbs={[
                { title: 'Admin Dashboard', href: '/admin/dashboard' },
                { title: 'Workflow Configuration', href: '/admin/workflow-config' },
            ]}
        >
            <Head title="Workflow Configuration" />
            <div className="flex flex-1 flex-col gap-6 p-4 sm:p-6">
                <HeroCard
                    icon={GitBranch}
                    title="Workflow Configuration"
                    description="Preview and configure workflow stages for each procurement mode."
                />
                <div className="grid gap-5 md:grid-cols-2 xl:grid-cols-3">
                    {workflows.map((workflow) => (
                        <Card key={workflow.mode} className="flex flex-col">
                            <CardHeader>
                                <CardTitle className="text-lg">{workflow.display_name}</CardTitle>
                                <CardDescription>{workflow.irr_section}</CardDescription>
                            </CardHeader>
                            <CardContent className="flex-1 space-y-4">
                                <div className="flex gap-2">
                                    <Badge variant={workflow.is_alternative_mode ? 'outline' : 'default'}>
                                        {workflow.is_alternative_mode ? 'Alternative' : 'Competitive'}
                                    </Badge>
                                    {workflow.is_customized && <Badge variant="secondary">Customized</Badge>}
                                </div>
                                <p className="text-muted-foreground line-clamp-3 text-sm">{workflow.description}</p>
                                <p className="text-sm">
                                    {workflow.stage_count} stages · {workflow.optional_stage_count} optional
                                </p>
                            </CardContent>
                            <CardFooter className="flex gap-2 border-t">
                                <Button
                                    variant="outline"
                                    nativeButton={false}
                                    render={<Link href={`/admin/workflow-config/${workflow.mode}/preview`} />}
                                >
                                    <Eye /> Preview
                                </Button>
                                <Button
                                    nativeButton={false}
                                    render={<Link href={`/admin/workflow-config/${workflow.mode}/edit`} />}
                                    className="flex-1"
                                >
                                    <Edit /> Configure
                                </Button>
                                {workflow.is_customized && (
                                    <Button
                                        variant="ghost"
                                        onClick={() => reset(workflow.mode)}
                                        aria-label="Reset to defaults"
                                    >
                                        <RotateCcw />
                                    </Button>
                                )}
                            </CardFooter>
                        </Card>
                    ))}
                </div>
            </div>
        </AppLayout>
    );
}
