import { Form, Head, Link } from '@inertiajs/react';
import ShopLayout from '../layouts/ShopLayout';

type DemoUser = { id: number; name: string; email: string };

export default function Dashboard({ shopName, user }: { shopName: string; user: DemoUser }) {
    return (
        <ShopLayout shopName={shopName}>
            <Head title="Dashboard (Demo)" />
            <h1 className="text-4xl font-bold text-slate-900">Dashboard</h1>
            <p className="mt-2 text-lg text-slate-600">এই page শুধু login করা user দেখতে পায়।</p>
            <div className="mt-8 max-w-xl space-y-2 rounded-2xl bg-white p-6 shadow-sm">
                <p><span className="font-medium">Name:</span> {user.name}</p>
                <p><span className="font-medium">Email:</span> {user.email}</p>
                <p><span className="font-medium">User id:</span> {user.id}</p>
            </div>
            {/* Class 26: নিজের order history-র link */}
            <Link href="/my-orders" className="mt-6 inline-block rounded-lg bg-teal-700 px-5 py-2.5 font-medium text-white hover:bg-teal-800">
                আমার Order দেখুন
            </Link>
            <Form action="/logout" method="post" className="mt-6">
                {({ processing }) => (
                    <button type="submit" disabled={processing} className="rounded-lg bg-slate-900 px-5 py-2.5 font-medium text-white hover:bg-red-700 disabled:opacity-50">
                        {processing ? 'Logging out...' : 'Logout'}
                    </button>
                )}
            </Form>
        </ShopLayout>
    );
}
