import Deskbook from '../components/Deskbook';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <Deskbook title={String(error.status)} narrow>
            <div className="deskbook-panel deskbook-article">
                <p className="deskbook-error-code">{error.status}</p>
                <h1>{error.message}</h1>
            </div>
        </Deskbook>
    );
}
