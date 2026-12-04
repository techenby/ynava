import { Form } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';
import { routes } from '@/lib/routes';

export default function Show({ is_trello_connected }: { is_trello_connected: boolean }) {
    return (
        <AppLayout title="Settings · ynava">
            <div className="header">
                <h1>Settings</h1>
            </div>

            <h2>Trello</h2>
            <p className="muted">
                {is_trello_connected ? (
                    'Connected. Paste a new key and token to replace them.'
                ) : (
                    <>
                        To add tasks from Trello cards, create a Power-Up at{' '}
                        <a href="https://trello.com/power-ups/admin">trello.com/power-ups/admin</a>, copy its API key,
                        then use the “Token” link next to it to get a token.
                    </>
                )}
            </p>
            <Form className="add" action={routes.settings.update()} method="put" errorBag="trello" resetOnSuccess>
                {({ errors }) => (
                    <>
                        <input
                            className="grow"
                            type="password"
                            name="api_key"
                            placeholder="API key"
                            autoComplete="off"
                            required
                        />
                        <input
                            className="grow"
                            type="password"
                            name="token"
                            placeholder="Token"
                            autoComplete="off"
                            required
                        />
                        <button className="primary" type="submit">
                            Save
                        </button>
                        {errors.api_key && <p className="field-error">{errors.api_key}</p>}
                        {errors.token && <p className="field-error">{errors.token}</p>}
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
