import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';
import Deskbook from '../../components/Deskbook';
import Field from '../../components/Field';

interface Props {
    workspace: string;
    article?: { id: number; title: string; body: string | null; edit_version: number };
}

export default function Edit({ workspace, article }: Props) {
    const [editVersion] = useState(article?.edit_version);
    const title = article ? 'Edit draft' : 'Write an article';
    const articleUrl = article ? '/articles/' + article.id : '/';

    return (
        <Deskbook title={title} workspace={workspace}>
            <Link className="deskbook-back" href="/">
                Knowledge
            </Link>
            <h1>{title}</h1>
            <Form
                action={article ? articleUrl : '/articles'}
                method={article ? 'put' : 'post'}
                className="deskbook-panel deskbook-form"
            >
                {({ errors, processing }) => (
                    <>
                        <span className="deskbook-status">Draft</span>
                        {editVersion !== undefined && <input type="hidden" name="edit_version" value={editVersion} />}
                        <Field name="title" label="Title" error={errors.title}>
                            <input
                                id="title"
                                name="title"
                                maxLength={180}
                                required
                                defaultValue={article?.title}
                                aria-invalid={Boolean(errors.title)}
                                aria-describedby={errors.title && 'title-error'}
                            />
                        </Field>
                        <Field name="body" label="Article content" error={errors.body}>
                            <textarea
                                id="body"
                                name="body"
                                rows={12}
                                maxLength={50000}
                                defaultValue={article?.body ?? ''}
                                aria-invalid={Boolean(errors.body)}
                                aria-describedby={errors.body && 'body-error'}
                            />
                        </Field>
                        {errors.edit_version && (
                            <p className="deskbook-error" role="alert">
                                {errors.edit_version}
                            </p>
                        )}
                        <div className="deskbook-form-actions">
                            <Link className="deskbook-quiet" href={articleUrl}>
                                Cancel
                            </Link>
                            <button className="deskbook-primary" disabled={processing}>
                                Save draft
                            </button>
                        </div>
                    </>
                )}
            </Form>
        </Deskbook>
    );
}
