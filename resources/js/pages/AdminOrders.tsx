import { Form, Head, Link } from '@inertiajs/react';
import ShopLayout from '../layouts/ShopLayout';

interface OrderRow {
    id: number;
    customer_name: string;
    phone: string;
    status: string;
    status_label: string;
    total: number;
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

const statuses = ['', 'pending', 'confirmed', 'shipped', 'delivered', 'cancelled'];

// Class 27: admin order তালিকা — status ছাঁকা, নাম/ফোন/নম্বর খোঁজা, pagination।
export default function AdminOrders({
    shopName,
    orders,
    filters,
    pagination,
}: {
    shopName: string;
    orders: OrderRow[];
    filters: { q: string; status: string };
    pagination: { total: number; per_page: number; current_page: number; last_page: number };
}) {
    const pageLink = (page: number) =>
        `/admin/orders?page=${page}&q=${encodeURIComponent(filters.q)}&status=${filters.status}`;
    return (
        <ShopLayout shopName={shopName}>
            <Head title="Admin Orders — DemoShop (Demo)" />
            <h1 className="text-4xl font-bold text-slate-900">Admin Orders</h1>
            <p className="mt-2 text-lg text-slate-600">
                মোট {pagination.total}টা order · প্রতি পাতায় {pagination.per_page}টা · সব demo data
            </p>

            <Form action="/admin/orders" method="get" className="mt-6 flex flex-wrap gap-3 rounded-2xl bg-white p-5 shadow-sm">
                <input
                    name="q"
                    defaultValue={filters.q}
                    placeholder="নাম, ফোন বা order নম্বর"
                    className="min-w-64 rounded-xl border border-slate-300 px-4 py-2"
                />
                <select name="status" defaultValue={filters.status} className="rounded-xl border border-slate-300 px-4 py-2">
                    {statuses.map((s) => (
                        <option key={s} value={s}>{s === '' ? 'সব status' : s}</option>
                    ))}
                </select>
                <button type="submit" className="rounded-xl bg-teal-700 px-5 py-2 font-bold text-white">খুঁজুন</button>
                <Link href="/admin/orders" className="rounded-xl bg-slate-200 px-5 py-2 font-bold">সব মুছুন</Link>
                <Link href="/admin/stats" className="rounded-xl bg-slate-900 px-5 py-2 font-bold text-white">বিক্রির হিসাব</Link>
            </Form>

            {orders.length === 0 ? (
                <div className="mt-8 max-w-xl rounded-2xl bg-white p-8 text-center shadow-sm">
                    <p className="text-xl font-semibold">কোনো order পাওয়া যায়নি</p>
                    <p className="mt-2 text-slate-500">শর্ত বদলে আবার খুঁজুন।</p>
                </div>
            ) : (
                <div className="mt-8 space-y-4">
                    {orders.map((order) => (
                        <Link
                            key={order.id}
                            href={`/admin/orders/${order.id}`}
                            className="flex flex-wrap items-center justify-between gap-3 rounded-2xl bg-white p-5 shadow-sm hover:ring-2 hover:ring-teal-600"
                        >
                            <span>
                                <span className="font-bold">Order #{order.id}</span>
                                <span className="ml-3 text-slate-600">{order.customer_name} · {order.phone}</span>
                                <span className="ml-3 text-sm text-slate-500">
                                    {order.items_count} ধরনের item{order.coupon_code ? ` · coupon ${order.coupon_code}` : ''}
                                </span>
                            </span>
                            <span className="flex items-center gap-3">
                                <span className={`rounded-full px-3 py-1 text-sm font-bold ${badge[order.status] ?? 'bg-slate-200'}`}>
                                    {order.status} · {order.status_label}
                                </span>
                                <span className="font-bold">{order.total} টাকা COD</span>
                            </span>
                        </Link>
                    ))}
                </div>
            )}

            <div className="mt-8 flex gap-3">
                {pagination.current_page > 1 && (
                    <Link href={pageLink(pagination.current_page - 1)} className="rounded-xl bg-white px-5 py-2 font-bold shadow-sm">আগের পাতা</Link>
                )}
                <span className="rounded-xl bg-slate-200 px-5 py-2 font-bold">
                    পাতা {pagination.current_page} / {pagination.last_page}
                </span>
                {pagination.current_page < pagination.last_page && (
                    <Link href={pageLink(pagination.current_page + 1)} className="rounded-xl bg-white px-5 py-2 font-bold shadow-sm">পরের পাতা</Link>
                )}
            </div>
        </ShopLayout>
    );
}
