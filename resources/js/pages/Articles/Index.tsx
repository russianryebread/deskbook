import { Form, Link } from '@inertiajs/react';
import Deskbook from '../../components/Deskbook';

interface Props {
    workspace: string;
    articles: {
        data: { id: number; title: string }[];
        prev_page_url: string | null;
        next_page_url: string | null;
    };
    search: string;
}

export default function Index({ workspace, articles, search }: Props) {
    return (
        <Deskbook title="Knowledge" workspace={workspace}>
            <div className="deskbook-panel">
                <section className="deskbook-search" aria-labelledby="knowledge-search">
                    <h1 id="knowledge-search">What do you need to know?</h1>
                    <label htmlFor="draft-search">Search drafts</label>
                    <Form key={search} action="/" method="get" className="deskbook-inline-form">
                        <input
                            id="draft-search"
                            type="search"
                            name="search"
                            placeholder="Search by title or content"
                            defaultValue={search}
                            maxLength={180}
                        />
                        <button className="deskbook-primary">Search</button>
                        {search && (
                            <Link className="deskbook-quiet" href="/">
                                Clear
                            </Link>
                        )}
                    </Form>
                </section>
                <section aria-labelledby="article-list">
                    <div className="deskbook-section-title">
                        <h2 id="article-list">{search ? 'Search results' : 'Recent drafts'}</h2>
                        <Link className="deskbook-secondary" href="/articles/create">
                            Write an article
                        </Link>
                    </div>
                    {articles.data.length ? (
                        <ul className="deskbook-list">
                            {articles.data.map((article) => (
                                <li key={article.id}>
                                    <Link href={'/articles/' + article.id}>{article.title}</Link>
                                </li>
                            ))}
                        </ul>
                    ) : (
                        <p className="deskbook-empty">
                            {search ? 'No drafts match your search.' : 'Your saved drafts will appear here.'}
                        </p>
                    )}
                    {(articles.prev_page_url || articles.next_page_url) && (
                        <nav className="deskbook-pagination" aria-label="Draft pages">
                            {articles.prev_page_url && <Link href={articles.prev_page_url}>Previous</Link>}
                            {articles.next_page_url && <Link href={articles.next_page_url}>Next</Link>}
                        </nav>
                    )}
                </section>
            </div>
        </Deskbook>
    );
}
