import Footer from '@/components/footer';
import Header from '@/components/header';
import { Badge } from '@/components/ui/badge';
import { Card, CardContent } from '@/components/ui/card';
import { Head } from '@inertiajs/react';
import { Mail } from 'lucide-react';
import type { ComponentPropsWithoutRef } from 'react';

function FacebookIcon(props: ComponentPropsWithoutRef<'svg'>) {
    return (
        <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" {...props}>
            <path d="M24 12.073C24 5.405 18.627 0 12 0S0 5.405 0 12.073c0 6.025 4.388 11.018 10.125 11.927v-8.437H7.078v-3.49h3.047V9.41c0-3.025 1.792-4.696 4.533-4.696 1.312 0 2.686.236 2.686.236v2.97H15.83c-1.491 0-1.956.93-1.956 1.884v2.27h3.328l-.532 3.49h-2.796V24C19.612 23.091 24 18.098 24 12.073Z" />
        </svg>
    );
}

function GithubIcon(props: ComponentPropsWithoutRef<'svg'>) {
    return (
        <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" {...props}>
            <path d="M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23a11.46 11.46 0 0 1 3-.404c1.02.005 2.045.138 3 .404 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12" />
        </svg>
    );
}

export default function Team() {
    const teamMembers = [
        {
            name: 'Mr. Uriel M. Melendres',
            role: 'Project Adviser',
            bio: 'Guided the team throughout the development process, providing expertise in blockchain technology and research methodology.',
            responsibilities: ['Project Guidance', 'Research Methodology', 'Team Mentorship'],
            image: '/images/team/adviser.jpg',
            github: 'https://github.com/urielmelendres',
            email: 'uriel.melendres@minsu.edu.ph',
            facebook: 'https://www.facebook.com/um1994',
        },
        {
            name: 'Leodyver S. Semilla',
            role: 'Team Leader / Developer',
            bio: 'Led the team and completed the full development of ProcuChain, implementing blockchain integration, system architecture, frontend, and backend development.',
            responsibilities: [
                'Team Leadership',
                'Full System Development',
                'Blockchain Integration',
                'System Architecture',
            ],
            image: '/images/team/leodyver.jpg',
            github: 'https://github.com/leodyversemilla07',
            email: 'semilla.leodyver@minsu.edu.ph',
            facebook: 'https://www.facebook.com/ldyvrsmll07',
        },
        {
            name: 'Bryle F. Maamo',
            role: 'Lead Researcher / Documentation',
            bio: 'Led the research efforts and authored the research paper, focusing on procurement processes and blockchain implementation theory.',
            responsibilities: [
                'Research Paper Writing',
                'Literature Review',
                'Methodology Development',
                'Documentation',
            ],
            image: '/images/team/bryle.png',
            github: 'https://github.com/Maamo16',
            email: 'maamo.bryle@minsu.edu.ph',
            facebook: 'https://www.facebook.com/bryle.famorcanmaamo',
        },
        {
            name: 'Adrian P. Gupit',
            role: 'Research Support / Assistant',
            bio: 'Provided support to the research efforts, assisting in data gathering and documentation for the research paper.',
            responsibilities: [
                'Research Assistance',
                'Data Collection',
                'Documentation Support',
                'Reference Management',
            ],
            image: '/images/team/adrian.jpg',
            github: 'https://github.com/adriangupit',
            email: 'adrian.gupit@minsu.edu.ph',
            facebook: 'https://www.facebook.com/adrian.gupit.71',
        },
    ];

    return (
        <>
            <Head title="Our Team">
                <meta
                    name="description"
                    content="Meet the talented professionals behind ProcuChain - revolutionizing government procurement through blockchain technology and innovative solutions."
                />
                <meta
                    name="keywords"
                    content="procuchain team, developers, blockchain experts, mindoro state university, capstone project"
                />

                {/* Open Graph / Facebook */}
                <meta property="og:type" content="website" />
                <meta property="og:url" content={window.location.href} />
                <meta property="og:title" content="Meet the ProcuChain Team" />
                <meta
                    property="og:description"
                    content="Meet the talented professionals behind ProcuChain - revolutionizing government procurement through blockchain technology and innovative solutions."
                />
                <meta property="og:image" content="/logo.png" />

                {/* Twitter */}
                <meta property="twitter:card" content="summary_large_image" />
                <meta property="twitter:url" content={window.location.href} />
                <meta property="twitter:title" content="Meet the ProcuChain Team" />
                <meta
                    property="twitter:description"
                    content="Meet the talented professionals behind ProcuChain - revolutionizing government procurement through blockchain technology and innovative solutions."
                />
                <meta property="twitter:image" content="/logo.png" />
            </Head>{' '}
            <div className="bg-background flex min-h-screen flex-col">
                <Header />

                <main className="grow">
                    <div className="container mx-auto px-4 py-16 sm:px-12 lg:px-16 xl:px-20">
                        {/* Hero Section */}
                        <div className="mx-auto mb-16 max-w-4xl text-center">
                            <h1 className="mb-4 text-4xl font-bold sm:text-5xl md:text-6xl">Our Team</h1>
                            <p className="text-muted-foreground text-lg">
                                Meet the dedicated individuals behind ProcuChain, working together to revolutionize
                                government procurement.
                            </p>
                        </div>

                        {/* Team Members Section */}
                        <div className="grid gap-8 md:grid-cols-2">
                            {teamMembers.map((member, index) => (
                                <Card key={index} className="border">
                                    <CardContent className="p-6">
                                        <div className="flex flex-col items-center gap-4 sm:flex-row sm:items-start sm:gap-6 md:gap-8">
                                            <div className="bg-card h-20 w-20 shrink-0 overflow-hidden rounded-full shadow-sm sm:h-24 sm:w-24 md:h-28 md:w-28">
                                                <img
                                                    src={member.image}
                                                    alt={member.name}
                                                    className="h-full w-full object-cover"
                                                    onError={(e) => {
                                                        e.currentTarget.src = `https://ui-avatars.com/api/?name=${member.name.replace(' ', '+')}&background=0D9488&color=fff&size=200`;
                                                    }}
                                                />
                                            </div>
                                            <div className="flex-1 text-center sm:text-left">
                                                <h3 className="mb-2 text-xl font-semibold">{member.name}</h3>
                                                <Badge className="bg-primary/10 text-primary mb-2 border-none text-xs sm:mb-3">
                                                    {member.role}
                                                </Badge>
                                                <p className="text-muted-foreground mb-3 text-xs sm:mb-4 sm:text-sm md:text-base">
                                                    {member.bio}
                                                </p>
                                                <div className="mb-3 flex flex-wrap gap-1.5 sm:mb-4 sm:gap-2">
                                                    {member.responsibilities.map((resp, idx) => (
                                                        <Badge
                                                            key={idx}
                                                            variant="secondary"
                                                            className="bg-card text-muted-foreground text-xs"
                                                        >
                                                            {resp}
                                                        </Badge>
                                                    ))}
                                                </div>
                                                <div className="flex justify-center gap-3 border-t pt-4 sm:justify-start">
                                                    {' '}
                                                    {member.github && (
                                                        <a
                                                            href={member.github}
                                                            target="_blank"
                                                            rel="noopener noreferrer"
                                                            className="text-muted-foreground hover:text-primary transition-colors"
                                                            aria-label={`${member.name}'s GitHub Profile`}
                                                        >
                                                            <GithubIcon className="size-5" />
                                                        </a>
                                                    )}
                                                    {member.email && (
                                                        <a
                                                            href={`mailto:${member.email}`}
                                                            className="text-muted-foreground hover:text-primary transition-colors"
                                                            aria-label={`Email ${member.name}`}
                                                        >
                                                            <Mail />
                                                        </a>
                                                    )}
                                                    {member.facebook && (
                                                        <a
                                                            href={member.facebook}
                                                            target="_blank"
                                                            rel="noopener noreferrer"
                                                            className="text-muted-foreground hover:text-primary transition-colors"
                                                            aria-label={`${member.name}'s Facebook Profile`}
                                                        >
                                                            <FacebookIcon className="size-5" />
                                                        </a>
                                                    )}
                                                </div>
                                            </div>
                                        </div>
                                    </CardContent>
                                </Card>
                            ))}
                        </div>
                    </div>
                </main>

                <Footer />
            </div>
        </>
    );
}
