import { Head, Link } from '@inertiajs/react';
import ShopLayout from '../layouts/ShopLayout';

interface StatusRow {
    status: string;
    status_label: string;
    count: number;
    total: number;
}

// Class 27: বিক্রির হিসাব — সংজ্ঞা পরিষ্কার, সব সংখ্যা server-এর aggregate।
// Revenue = delivered order-এর মোট (COD হাতে পাওয়া টাকা)।
// Pipeline = pending+confirmed+shipped (এখনো পথে)। Cancelled হিসাবে নয়।
export default function AdminStats({
    shopName,
    totalOrders,
    deliveredRevenue,
    pipelineTotal,
    byStatus,
    topProducts,
    lowStock,
}: {
    shopName: string;
    totalOrders: number;
    deliveredRevenue: number;
    pipelineTotal: number;
    byStatus: StatusRow[];
    topProducts: { name: string; quantity: number }[];
    lowStock: { id: number; name: string; price: number; stock: number }[];
}) {
    return (
        <ShopLayout shopName={shopName}>
            <Head title="বিক্রির হিসাব — DemoShop (Demo)" />
            <h1 className="text-4xl font-bold text-slate-900">বিক্রির হিসাব</h1>
            <p className="mt-2 text-lg text-slate-600">সব demo data · টাকা integer টাকায় · হিসাব server-এ</p>

            <div className="mt-8 grid gap-5 md:grid-cols-3">
                <section className="rounded-2xl bg-white p-6 shadow-sm">
                    <p className="text-slate-500">মোট order</p>
                    <p className="mt-1 text-4xl font-bold">{totalOrders}টা</p>
                </section>
                <section className="rounded-2xl bg-teal-700 p-6 text-white shadow-sm">
                    <p>Delivered revenue (হাতে পাওয়া COD)</p>
                    <p className="mt-1 text-4xl font-bold">{deliveredRevenue} টাকা</p>
                </section>
                <section className="rounded-2xl bg-amber-100 p-6 shadow-sm">
                    <p className="text-amber-900">Pipeline (pending+confirmed+shipped)</p>
                    <p className="mt-1 text-4xl font-bold">{pipelineTotal} টাকা</p>
                </section>
            </div>

            <div className="mt-6 grid gap-6 md:grid-cols-3">
                <section className="rounded-2xl bg-white p-6 shadow-sm">
                    <h2 className="text-xl font-bold">Status অনুযায়ী</h2>
                    <ul className="mt-3 space-y-2">
                        {byStatus.map((row) => (
                            <li key={row.status} className="flex justify-between">
                                <span>{row.status} ({row.status_label})</span>
                                <span className="font-bold">{row.count}টা · {row.total} টাকা</span>
                            </li>
                        ))}
                    </ul>
                </section>
                <section className="rounded-2xl bg-white p-6 shadow-sm">
                    <h2 className="text-xl font-bold">সবচেয়ে বেশি বিক্রি</h2>
                    <p className="text-sm text-slate-500">Cancelled order বাদে quantity</p>
                    <ul className="mt-3 space-y-2">
                        {topProducts.map((row) => (
                            <li key={row.name} className="flex justify-between">
                                <span>{row.name}</span>
                                <span className="font-bold">{row.quantity}টা</span>
                            </li>
                        ))}
                    </ul>
                </section>
                <section className="rounded-2xl bg-white p-6 shadow-sm">
                    <h2 className="text-xl font-bold">সবচেয়ে কম stock</h2>
                    <ul className="mt-3 space-y-2">
                        {lowStock.map((row) => (
                            <li key={row.id} className="flex justify-between">
                                <span>{row.name}</span>
                                <span className="font-bold">stock {row.stock}</span>
                            </li>
                        ))}
                    </ul>
                    <Link href="/admin/products" className="mt-4 inline-block font-bold text-teal-700">
                        Product পরিচালনা →
                    </Link>
                </section>
            </div>
        </ShopLayout>
    );
}
