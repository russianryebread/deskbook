import { Link } from '@inertiajs/react';
import Deskbook from '../../components/Deskbook';

interface Props {
    workspace: string;
    article: { id: number; title: string; body: string | null };
}

export default function Show({ workspace, article }: Props) {
    return (
        <Deskbook title={article.title} workspace={workspace}>
            <Link className="deskbook-back" href="/">
                Knowledge
            </Link>
            <article className="deskbook-panel deskbook-article">
                <div className="deskbook-section-title">
                    <span className="deskbook-status">Draft</span>
                    <Link className="deskbook-secondary" href={'/articles/' + article.id + '/edit'}>
                        Edit draft
                    </Link>
                </div>
                <h1>{article.title}</h1>
                {article.body ? (
                    <div className="deskbook-prose">{article.body}</div>
                ) : (
                    <p className="deskbook-caption">This draft is empty.</p>
                )}
            </article>
        </Deskbook>
    );
}
