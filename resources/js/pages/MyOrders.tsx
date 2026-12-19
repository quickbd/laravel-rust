import { Head, Link } from '@inertiajs/react';
import ShopLayout from '../layouts/ShopLayout';

interface OrderRow {
    id: number;
    status: string;
    status_label: string;
    total: number;
    discount: number;
    coupon_code: string | null;
    items_count: number;
    created_at: string;
}

const badge: Record<string, string> = {
    pending: 'bg-amber-100 text-amber-900',
    confirmed: 'bg-sky-100 text-sky-900',
    shipped: 'bg-violet-100 text-violet-900',
    delivered: 'bg-teal-100 text-teal-900',
    cancelled: 'bg-red-100 text-red-900',
};

// Class 26: আমার order তালিকা — শুধু নিজের order, সর্বশেষ আগে।
export default function MyOrders({
    shopName,
    orders,
    pagination,
}: {
    shopName: string;
    orders: OrderRow[];
    pagination: { total: number; per_page: number; current_page: number; last_page: number };
}) {
    return (
        <ShopLayout shopName={shopName}>
            <Head title="আমার Order — DemoShop (Demo)" />
            <h1 className="text-4xl font-bold text-slate-900">আমার Order</h1>
            <p className="mt-2 text-lg text-slate-600">
                মোট {pagination.total}টা order · প্রতি পাতায় {pagination.per_page}টা · সব demo data
            </p>

            {orders.length === 0 ? (
                <div className="mt-8 max-w-xl rounded-2xl bg-white p-8 text-center shadow-sm">
                    <p className="text-xl font-semibold">এখনো কোনো order নেই</p>
                    <p className="mt-2 text-slate-500">Shop থেকে পছন্দের product বেছে order দিন।</p>
                    <Link href="/shop" className="mt-5 inline-block rounded-xl bg-teal-700 px-6 py-3 font-bold text-white">
                        Shop দেখুন
                    </Link>
                </div>
            ) : (
                <div className="mt-8 space-y-4">
                    {orders.map((order) => (
                        <Link
                            key={order.id}
                            href={`/my-orders/${order.id}`}
                            className="flex flex-wrap items-center justify-between gap-3 rounded-2xl bg-white p-5 shadow-sm hover:ring-2 hover:ring-teal-600"
                        >
                            <span>
                                <span className="font-bold">Order #{order.id}</span>
                                <span className="ml-3 text-sm text-slate-500">
                                    {order.items_count} ধরনের item
                                    {order.coupon_code ? ` · coupon ${order.coupon_code}` : ''}
                                </span>
                            </span>
                            <span className={`rounded-full px-3 py-1 text-sm font-medium ${badge[order.status] ?? 'bg-slate-100'}`}>
                                {order.status} · {order.status_label}
                            </span>
                            <span className="text-lg font-bold">{order.total} টাকা (COD)</span>
                        </Link>
                    ))}
                </div>
            )}

            {pagination.last_page > 1 && (
                <div className="mt-8 flex gap-2">
                    {Array.from({ length: pagination.last_page }, (_, i) => i + 1).map((page) => (
                        <Link
                            key={page}
                            href={`/my-orders?page=${page}`}
                            className={`rounded-lg px-4 py-2 font-medium ${
                                page === pagination.current_page
                                    ? 'bg-teal-700 text-white'
                                    : 'bg-white text-slate-700 shadow-sm'
                            }`}
                        >
                            {page}
                        </Link>
                    ))}
                </div>
            )}
        </ShopLayout>
    );
}
