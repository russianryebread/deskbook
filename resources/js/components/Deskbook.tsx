import { Form, Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface Props {
    title: string;
    workspace?: string;
    signedIn?: boolean;
    narrow?: boolean;
    children: ReactNode;
}

export default function Deskbook({ title, workspace, signedIn = Boolean(workspace), narrow, children }: Props) {
    const { component } = usePage();

    return (
        <div className="deskbook">
            <Head title={title + ' · Deskbook'} />
            <header className="deskbook-header">
                <div className="deskbook-bar">
                    <Link className="deskbook-brand" href="/">
                        <span className="deskbook-mark" aria-hidden="true">
                            <span />
                            <span />
                            <span />
                        </span>
                        <span className="deskbook-wordmark">
                            <span className="deskbook-brand-name">
                                {workspace ? workspace + ' Deskbook' : 'Deskbook'}
                            </span>
                            <span className="deskbook-tagline">Company knowledge for people and agents.</span>
                        </span>
                    </Link>
                    {signedIn && (
                        <nav className="deskbook-nav" aria-label="Workspace navigation">
                            {workspace && (
                                <Link href="/" aria-current={component === 'Articles/Index' ? 'page' : undefined}>
                                    Knowledge
                                </Link>
                            )}
                            <details className="deskbook-account">
                                <summary>Account</summary>
                                <Form action="/logout" method="post" className="deskbook-account-panel">
                                    {({ processing }) => (
                                        <button className="deskbook-quiet" disabled={processing}>
                                            Sign out
                                        </button>
                                    )}
                                </Form>
                            </details>
                        </nav>
                    )}
                </div>
            </header>
            <main className={narrow ? 'deskbook-main deskbook-narrow' : 'deskbook-main'}>{children}</main>
        </div>
    );
}
