import { Form, Head, Link } from '@inertiajs/react';
import ShopLayout from '../layouts/ShopLayout';

interface NotificationRow {
    id: number;
    kind: string;
    title: string;
    body: string;
    url: string | null;
    read: boolean;
    created_at: string;
}

// Class 29: নিজের notification তালিকা — unread গাঢ়, পড়লে হালকা।
export default function Notifications({
    shopName,
    notifications,
    unreadCount,
}: {
    shopName: string;
    notifications: NotificationRow[];
    unreadCount: number;
}) {
    return (
        <ShopLayout shopName={shopName}>
            <Head title="Notification — DemoShop (Demo)" />
            <div className="flex flex-wrap items-center justify-between gap-3">
                <h1 className="text-4xl font-bold text-slate-900">Notification</h1>
                {unreadCount > 0 && (
                    <Form action="/notifications/read-all" method="post">
                        <button type="submit" className="rounded-lg bg-teal-700 px-4 py-2 text-white">
                            সব পড়া হয়েছে ({unreadCount})
                        </button>
                    </Form>
                )}
            </div>
            <p className="mt-2 text-lg text-slate-600">
                অপঠিত {unreadCount}টা · সব demo data
            </p>
            {notifications.length === 0 ? (
                <div className="mt-8 rounded-xl bg-white p-8 text-center shadow">
                    <p className="text-xl font-semibold">এখনো কোনো notification নেই</p>
                    <p className="mt-2 text-slate-600">Order দিলে এখানে খবর আসবে।</p>
                    <Link href="/shop" className="mt-4 inline-block rounded-lg bg-slate-900 px-5 py-2 text-white">
                        Shop দেখুন
                    </Link>
                </div>
            ) : (
                <ul className="mt-8 space-y-3">
                    {notifications.map((n) => (
                        <li
                            key={n.id}
                            className={`rounded-xl p-5 shadow ${n.read ? 'bg-white' : 'bg-teal-50 ring-2 ring-teal-600'}`}
                        >
                            <div className="flex flex-wrap items-start justify-between gap-3">
                                <div>
                                    <p className="text-lg font-semibold">
                                        {n.read ? '' : '● '}
                                        {n.title}
                                    </p>
                                    <p className="mt-1 text-slate-700">{n.body}</p>
                                    {n.url && (
                                        <Link href={n.url} className="mt-2 inline-block font-medium text-teal-700 underline">
                                            বিস্তারিত দেখুন
                                        </Link>
                                    )}
                                </div>
                                {!n.read && (
                                    <Form action={`/notifications/${n.id}/read`} method="post">
                                        <button type="submit" className="rounded-lg bg-slate-900 px-3 py-1 text-sm text-white">
                                            পড়া হয়েছে
                                        </button>
                                    </Form>
                                )}
                            </div>
                        </li>
                    ))}
                </ul>
            )}
        </ShopLayout>
    );
}
