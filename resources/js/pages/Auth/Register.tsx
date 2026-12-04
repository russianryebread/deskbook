import { Form, Link } from '@inertiajs/react';
import Deskbook from '../../components/Deskbook';
import Field from '../../components/Field';

export default function Register() {
    return (
        <Deskbook title="Create an account" narrow>
            <h1>Create an account</h1>
            <Form
                action="/register"
                method="post"
                className="deskbook-panel deskbook-form"
                resetOnError={['password', 'password_confirmation']}
            >
                {({ errors, processing }) => (
                    <>
                        <Field name="name" label="Name" error={errors.name}>
                            <input
                                id="name"
                                name="name"
                                autoComplete="name"
                                maxLength={120}
                                required
                                aria-invalid={Boolean(errors.name)}
                                aria-describedby={errors.name && 'name-error'}
                            />
                        </Field>
                        <Field name="email" label="Email" error={errors.email}>
                            <input
                                id="email"
                                name="email"
                                type="email"
                                autoComplete="username"
                                maxLength={255}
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
                                autoComplete="new-password"
                                required
                                aria-invalid={Boolean(errors.password)}
                                aria-describedby={errors.password && 'password-error'}
                            />
                        </Field>
                        <Field
                            name="password_confirmation"
                            label="Confirm password"
                            error={errors.password_confirmation}
                        >
                            <input
                                id="password_confirmation"
                                name="password_confirmation"
                                type="password"
                                autoComplete="new-password"
                                required
                                aria-invalid={Boolean(errors.password_confirmation)}
                                aria-describedby={errors.password_confirmation && 'password_confirmation-error'}
                            />
                        </Field>
                        <button className="deskbook-primary" disabled={processing}>
                            Create account
                        </button>
                    </>
                )}
            </Form>
            <p className="deskbook-caption">
                Already have an account? <Link href="/login">Sign in</Link>
            </p>
        </Deskbook>
    );
}
