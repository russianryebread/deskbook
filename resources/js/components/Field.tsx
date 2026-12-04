import type { ReactNode } from 'react';

interface Props {
    name: string;
    label: string;
    error?: string;
    children: ReactNode;
}

export default function Field({ name, label, error, children }: Props) {
    return (
        <div className="deskbook-field">
            <label htmlFor={name}>{label}</label>
            {children}
            {error && (
                <p className="deskbook-error" id={name + '-error'} role="alert">
                    {error}
                </p>
            )}
        </div>
    );
}
