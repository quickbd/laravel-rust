import { Head, Link } from '@inertiajs/react';
import { useEcho } from '@laravel/echo-react';
import { useState } from 'react';
import ShopLayout from '../layouts/ShopLayout';

interface OrderItemRow {
    product_name: string;
    price: number;
    quantity: number;
    line_total: number;
}

const steps = ['pending · অপেক্ষায়', 'confirmed · নিশ্চিত', 'shipped · পাঠানো হয়েছে', 'delivered · পৌঁছেছে'];

// Class 26: একটা order-এর বিস্তারিত — snapshot item, হিসাব, status timeline।
// Status বদলান admin (Class 27), customer এখানে শুধু দেখে।
export default function MyOrderDetails({
    shopName,
    order,
    items,
}: {
    shopName: string;
    order: {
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
        created_at: string;
    };
    items: OrderItemRow[];
}) {
    // Class 31: admin status বদলালে page refresh ছাড়াই এখানে বদলে যায়।
    // Private channel orders.{id} — অনুমতি server-এ যাচাই হয়।
    const [live, setLive] = useState({
        status: order.status,
        status_label: order.status_label,
        status_step: order.status_step,
    });
    useEcho<{ status: string; status_label: string }>(
        `orders.${order.id}`,
        'OrderStatusChanged',
        (event) => {
            const step = ['pending', 'confirmed', 'shipped', 'delivered'].indexOf(event.status);
            setLive({ status: event.status, status_label: event.status_label, status_step: step });
        },
    );
    return (
        <ShopLayout shopName={shopName}>
            <Head title={`Order #${order.id} — DemoShop (Demo)`} />
            <Link href="/my-orders" className="text-sm font-medium text-teal-700 hover:underline">
                ← আমার সব order
            </Link>
            <h1 className="mt-3 text-4xl font-bold text-slate-900">Order #{order.id}</h1>
            <p className="mt-2 text-lg text-slate-600">
                অবস্থা: {live.status} · {live.status_label} · Cash on Delivery
            </p>

            {live.status === 'cancelled' ? (
                <div className="mt-6 max-w-2xl rounded-2xl bg-red-50 p-5 font-medium text-red-900">
                    এই order বাতিল হয়েছে — পণ্য পাঠানো হবে না, টাকাও দিতে হবে না।
                </div>
            ) : (
                <ol className="mt-8 flex max-w-2xl flex-wrap gap-2">
                    {steps.map((label, i) => (
                        <li
                            key={label}
                            className={`rounded-full px-4 py-2 text-sm font-medium ${
                                i <= live.status_step ? 'bg-teal-700 text-white' : 'bg-white text-slate-400 shadow-sm'
                            }`}
                        >
                            {i < live.status_step ? '✓ ' : ''}
                            {label}
                        </li>
                    ))}
                </ol>
            )}

            <div className="mt-8 max-w-2xl rounded-2xl bg-white p-8 shadow-sm">
                <h2 className="text-xl font-bold">Order-এর item (snapshot দাম)</h2>
                <div className="mt-4 space-y-2">
                    {items.map((item, i) => (
                        <p key={i} className="flex justify-between text-sm">
                            <span>
                                {item.product_name} — {item.price} টাকা × {item.quantity}
                            </span>
                            <span className="font-semibold">{item.line_total} টাকা</span>
                        </p>
                    ))}
                </div>
                <hr className="my-4" />
                <p className="flex justify-between">
                    <span>Subtotal</span>
                    <span className="font-semibold">{order.subtotal} টাকা</span>
                </p>
                <p className="flex justify-between">
                    <span>Coupon ছাড়{order.coupon_code ? ` (${order.coupon_code})` : ''}</span>
                    <span className="font-semibold text-teal-700">− {order.discount} টাকা</span>
                </p>
                <p className="flex justify-between">
                    <span>Delivery charge</span>
                    <span className="font-semibold">
                        {order.delivery_charge === 0 ? 'ফ্রি' : `${order.delivery_charge} টাকা`}
                    </span>
                </p>
                <p className="mt-2 flex justify-between text-lg font-bold">
                    <span>মোট (COD)</span>
                    <span>{order.total} টাকা</span>
                </p>
                <p className="mt-4 text-sm text-slate-500">
                    {order.customer_name} · {order.phone} · {order.address} (demo তথ্য)
                </p>
            </div>
        </ShopLayout>
    );
}
