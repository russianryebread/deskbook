import { Form, Link } from '@inertiajs/react';
import Deskbook from '../../components/Deskbook';
import Field from '../../components/Field';

export default function Login() {
    return (
        <Deskbook title="Sign in" narrow>
            <h1>Sign in</h1>
            <Form action="/login" method="post" className="deskbook-panel deskbook-form" resetOnError={['password']}>
                {({ errors, processing }) => (
                    <>
                        <Field name="email" label="Email" error={errors.email}>
                            <input
                                id="email"
                                name="email"
                                type="email"
                                autoComplete="username"
                                required
                                aria-invalid={Boolean(errors.email)}
                                aria-describedby={errors.email && 'email-error'}
                            />
                        </Field>
                        <Field name="password" label="Password" error={errors.password}>
                            <input
                                id="password"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                required
                                aria-invalid={Boolean(errors.password)}
                                aria-describedby={errors.password && 'password-error'}
                            />
                        </Field>
                        <button className="deskbook-primary" disabled={processing}>
                            Sign in
                        </button>
                    </>
                )}
            </Form>
            <p className="deskbook-caption">
                New to Deskbook? <Link href="/register">Create an account</Link>
            </p>
        </Deskbook>
    );
}
