import { HeroCard } from '@/components/hero-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import AppLayout from '@/layouts/app-layout';
import { Head, Link, router } from '@inertiajs/react';
import { Edit, FileText } from 'lucide-react';

interface Stage {
    stage: string;
    display_name: string;
    description: string;
    required_count: number;
    optional_count: number;
    total_count: number;
    is_customized: boolean;
}
interface Mode {
    value: string;
    display_name: string;
    is_alternative: boolean;
}
interface Props {
    selectedMode: string;
    selectedModeDisplayName: string;
    modes: Mode[];
    preProcurement: Stage[];
    procurement: Stage[];
    postProcurement: Stage[];
}

export default function StageDocumentConfigs(props: Props) {
    const phases = [
        ['Pre-Procurement', props.preProcurement],
        ['Procurement', props.procurement],
        ['Post-Procurement', props.postProcurement],
    ] as const;
    return (
        <AppLayout
            breadcrumbs={[
                { title: 'Admin Dashboard', href: '/admin/dashboard' },
                { title: 'Stage Document Configuration', href: '/admin/stage-documents' },
            ]}
        >
            <Head title="Stage Document Configuration" />
            <div className="flex flex-1 flex-col gap-6 p-4 sm:p-6">
                <HeroCard
                    icon={FileText}
                    title="Stage Document Configuration"
                    description="Review document requirements by procurement mode and workflow stage."
                />
                <div className="flex flex-wrap items-center gap-3 rounded-lg border bg-card p-4">
                    <label htmlFor="mode" className="font-medium">
                        Procurement mode
                    </label>
                    <Select
                        id="mode"
                        items={props.modes.map((mode) => ({ value: mode.value, label: mode.display_name }))}
                        value={props.selectedMode}
                        onValueChange={(value) => value && router.get('/admin/stage-documents', { mode: value })}
                    >
                        <SelectTrigger className="h-9">
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                            {props.modes.map((mode) => (
                                <SelectItem key={mode.value} value={mode.value}>
                                    {mode.display_name}
                                </SelectItem>
                            ))}
                        </SelectContent>
                    </Select>
                    <Badge variant="outline">{props.selectedModeDisplayName}</Badge>
                </div>
                <div className="space-y-6">
                    {phases.map(([title, stages]) => (
                        <Card key={title}>
                            <CardHeader>
                                <CardTitle>{title}</CardTitle>
                                <CardDescription>
                                    Required and optional documents for each workflow stage.
                                </CardDescription>
                            </CardHeader>
                            <CardContent className="space-y-3">
                                {stages.map((stage) => (
                                    <div
                                        key={stage.stage}
                                        className="flex flex-wrap items-center gap-3 rounded-lg border p-4"
                                    >
                                        <FileText className="text-muted-foreground" />
                                        <div className="min-w-0 flex-1">
                                            <p className="font-medium">{stage.display_name}</p>
                                            <p className="text-muted-foreground text-sm">{stage.description}</p>
                                        </div>
                                        <span className="text-sm">
                                            {stage.required_count} required · {stage.optional_count} optional
                                        </span>
                                        {stage.is_customized && <Badge variant="secondary">Customized</Badge>}
                                        <Button
                                            variant="outline"
                                            size="sm"
                                            nativeButton={false}
                                            render={
                                                <Link
                                                    href={`/admin/stage-documents/${props.selectedMode}/${stage.stage}/edit`}
                                                />
                                            }
                                        >
                                            <Edit /> Configure
                                        </Button>
                                    </div>
                                ))}
                            </CardContent>
                        </Card>
                    ))}
                </div>
            </div>
        </AppLayout>
    );
}
