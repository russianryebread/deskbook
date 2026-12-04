import { Form, Head, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface Props {
    title: string;
    workspace?: string;
    signedIn?: boolean;
    narrow?: boolean;
    children: ReactNode;
}

export default function Deskbook({ title, workspace, signedIn = Boolean(workspace), narrow, children }: Props) {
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
                        <span className="deskbook-brand-name">{workspace ? workspace + ' Deskbook' : 'Deskbook'}</span>
                    </Link>
                    {signedIn && (
                        <Form action="/logout" method="post" className="ml-auto">
                            {({ processing }) => (
                                <button className="deskbook-quiet" disabled={processing}>
                                    Sign out
                                </button>
                            )}
                        </Form>
                    )}
                </div>
            </header>
            <main className={narrow ? 'deskbook-main deskbook-narrow' : 'deskbook-main'}>{children}</main>
        </div>
    );
}
