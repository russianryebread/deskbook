import { Form } from '@inertiajs/react';
import Deskbook from '../../components/Deskbook';
import Field from '../../components/Field';

export default function Create() {
    return (
        <Deskbook title="Create a workspace" narrow signedIn>
            <h1>Create a workspace</h1>
            <p className="deskbook-caption">Give your private knowledge base a name.</p>
            <Form action="/workspace" method="post" className="deskbook-panel deskbook-form">
                {({ errors, processing }) => (
                    <>
                        <Field name="name" label="Workspace name" error={errors.name}>
                            <input
                                id="name"
                                name="name"
                                maxLength={120}
                                required
                                aria-invalid={Boolean(errors.name)}
                                aria-describedby={errors.name && 'name-error'}
                            />
                        </Field>
                        <button className="deskbook-primary" disabled={processing}>
                            Create workspace
                        </button>
                    </>
                )}
            </Form>
        </Deskbook>
    );
}
