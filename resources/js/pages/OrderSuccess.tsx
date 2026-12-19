import { Head, Link } from '@inertiajs/react';
import ShopLayout from '../layouts/ShopLayout';

interface OrderItemRow {
    product_name: string;
    price: number;
    quantity: number;
    line_total: number;
}

// Class 25: order সফল page — snapshot নাম/দামসহ পুরো হিসাব।
export default function OrderSuccess({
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
    };
    items: OrderItemRow[];
}) {
    return (
        <ShopLayout shopName={shopName}>
            <Head title="Order সফল — DemoShop (Demo)" />
            <div className="mx-auto max-w-2xl rounded-2xl bg-white p-8 shadow-sm">
                <p className="text-4xl">✓</p>
                <h1 className="mt-2 text-3xl font-bold">Order দেওয়া হয়েছে</h1>
                <p className="mt-1 text-slate-500">
                    Order নম্বর {order.id} · অবস্থা: {order.status} (pending মানে অপেক্ষায়) ·
                    Cash on Delivery — পণ্য হাতে পেয়ে {order.total} টাকা দিন।
                </p>
                <div className="mt-6 space-y-2">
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
                <Link
                    href="/shop"
                    className="mt-6 inline-block rounded-xl bg-teal-700 px-6 py-3 font-bold text-white"
                >
                    আরও কেনাকাটা করুন
                </Link>
                {/* Class 26: order পরে my-orders-এ দেখা যাবে */}
                <Link href="/my-orders" className="ml-3 mt-6 inline-block rounded-xl bg-slate-900 px-6 py-3 font-bold text-white">
                    আমার Order
                </Link>
            </div>
        </ShopLayout>
    );
}
