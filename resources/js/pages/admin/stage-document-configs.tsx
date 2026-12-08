import { HeroCard } from '@/components/hero-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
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
                <Card>
                    <CardContent>
                        <FieldGroup className="max-w-sm">
                            <Field>
                                <FieldLabel htmlFor="procurement-mode">Procurement mode</FieldLabel>
                                <Select
                                    items={props.modes.map((mode) => ({ value: mode.value, label: mode.display_name }))}
                                    value={props.selectedMode}
                                    onValueChange={(value) => {
                                        if (value && value !== props.selectedMode) {
                                            router.get(
                                                '/admin/stage-documents',
                                                { mode: value },
                                                { preserveScroll: true },
                                            );
                                        }
                                    }}
                                >
                                    <SelectTrigger
                                        id="procurement-mode"
                                        className="min-h-8 w-full whitespace-normal data-[size=default]:h-auto *:data-[slot=select-value]:line-clamp-none"
                                    >
                                        <SelectValue className="min-w-0" />
                                    </SelectTrigger>
                                    <SelectContent align="start" alignItemWithTrigger={false}>
                                        <SelectGroup>
                                            {props.modes.map((mode) => (
                                                <SelectItem key={mode.value} value={mode.value}>
                                                    <span className="whitespace-normal">{mode.display_name}</span>
                                                </SelectItem>
                                            ))}
                                        </SelectGroup>
                                    </SelectContent>
                                </Select>
                            </Field>
                        </FieldGroup>
                    </CardContent>
                </Card>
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
