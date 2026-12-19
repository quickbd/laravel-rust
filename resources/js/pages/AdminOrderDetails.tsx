import { Form, Head, Link, usePage } from '@inertiajs/react';
import ShopLayout from '../layouts/ShopLayout';

interface AdminOrder {
    id: number;
    customer_name: string;
    phone: string;
    address: string;
    subtotal: number;
    discount: number;
    delivery_charge: number;
    total: number;
    coupon_code: string | null;
    status: string;
    status_label: string;
    status_step: number;
    allowed_next: string[];
    created_at: string;
}

interface Item {
    product_name: string;
    price: number;
    quantity: number;
    line_total: number;
}

const nextLabel: Record<string, string> = {
    confirmed: 'Confirmed করুন (নিশ্চিত)',
    shipped: 'Shipped করুন (পাঠানো হয়েছে)',
    delivered: 'Delivered করুন (পৌঁছেছে)',
    cancelled: 'Cancel করুন (বাতিল, stock ফেরত)',
};

// Class 27: admin order বিস্তারিত — status বদলের বোতাম শুধু নিয়মের ভেতরে,
// আসল যাচাই server-এ। Cancel-এ stock ফেরত যায়।
export default function AdminOrderDetails({
    shopName,
    order,
    items,
}: {
    shopName: string;
    order: AdminOrder;
    items: Item[];
}) {
    const { flash } = usePage().props as unknown as { flash?: { toast?: string } };
    return (
        <ShopLayout shopName={shopName}>
            <Head title={`Admin Order #${order.id} — DemoShop (Demo)`} />
            <Link href="/admin/orders" className="font-bold text-teal-700">← সব order</Link>
            <h1 className="mt-3 text-4xl font-bold text-slate-900">
                Order #{order.id} — {order.status} ({order.status_label})
            </h1>
            {flash?.toast && (
                <p className="mt-4 rounded-xl bg-amber-100 px-5 py-3 font-semibold text-amber-900">{flash.toast}</p>
            )}

            <div className="mt-8 grid gap-6 md:grid-cols-2">
                <section className="rounded-2xl bg-white p-6 shadow-sm">
                    <h2 className="text-xl font-bold">ক্রেতার তথ্য (snapshot, demo data)</h2>
                    <p className="mt-3">{order.customer_name}</p>
                    <p>{order.phone}</p>
                    <p className="text-slate-600">{order.address}</p>
                    <h2 className="mt-6 text-xl font-bold">Item</h2>
                    <ul className="mt-3 space-y-2">
                        {items.map((item, i) => (
                            <li key={i} className="flex justify-between">
                                <span>{item.product_name} — {item.price} × {item.quantity}</span>
                                <span className="font-bold">{item.line_total} টাকা</span>
                            </li>
                        ))}
                    </ul>
                    <div className="mt-4 space-y-1 border-t border-slate-200 pt-4">
                        <p className="flex justify-between"><span>Subtotal</span><span>{order.subtotal} টাকা</span></p>
                        <p className="flex justify-between"><span>ছাড়{order.coupon_code ? ` (${order.coupon_code})` : ''}</span><span>-{order.discount} টাকা</span></p>
                        <p className="flex justify-between"><span>Delivery</span><span>{order.delivery_charge} টাকা</span></p>
                        <p className="flex justify-between text-lg font-bold"><span>মোট COD</span><span>{order.total} টাকা</span></p>
                    </div>
                </section>

                <section className="rounded-2xl bg-white p-6 shadow-sm">
                    <h2 className="text-xl font-bold">Status বদল</h2>
                    <p className="mt-2 text-slate-600">
                        নিয়ম: pending → confirmed → shipped → delivered। Cancel শুধু shipped হওয়ার আগে,
                        তখন stock ফেরত যায়। Delivered ও cancelled শেষ অবস্থা।
                    </p>
                    {order.allowed_next.length === 0 ? (
                        <p className="mt-5 rounded-xl bg-slate-100 px-5 py-3 font-semibold">
                            এই order শেষ অবস্থায় — আর বদলানো যাবে না।
                        </p>
                    ) : (
                        <div className="mt-5 space-y-3">
                            {order.allowed_next.map((next) => (
                                <Form
                                    key={next}
                                    action={`/admin/orders/${order.id}/status`}
                                    method="post"
                                    onSubmit={(e) => {
                                        if (next === 'cancelled' && !window.confirm('Order বাতিল করবেন? Stock ফেরত যাবে।')) {
                                            e.preventDefault();
                                        }
                                    }}
                                >
                                    <input type="hidden" name="status" value={next} />
                                    <button
                                        type="submit"
                                        className={`w-full rounded-xl px-5 py-3 font-bold text-white ${next === 'cancelled' ? 'bg-red-700' : 'bg-teal-700'}`}
                                    >
                                        {nextLabel[next] ?? next}
                                    </button>
                                </Form>
                            ))}
                        </div>
                    )}
                </section>
            </div>
        </ShopLayout>
    );
}
