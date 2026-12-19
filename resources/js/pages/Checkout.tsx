import { Form, Head, Link } from '@inertiajs/react';
import ShopLayout from '../layouts/ShopLayout';

interface CheckoutItem {
    product_id: number;
    name: string;
    price: number;
    stock: number;
    quantity: number;
    line_total: number;
}

// Class 25: checkout page — coupon যাচাই, COD order form।
// হিসাব সব server থেকে আসে; এই page শুধু দেখায় আর form পাঠায়।
export default function Checkout({
    shopName,
    customerName,
    items,
    subtotal,
    discount,
    deliveryCharge,
    total,
    couponCode,
    couponError,
}: {
    shopName: string;
    customerName: string;
    items: CheckoutItem[];
    subtotal: number;
    discount: number;
    deliveryCharge: number;
    total: number;
    couponCode: string;
    couponError: string;
}) {
    return (
        <ShopLayout shopName={shopName}>
            <Head title="Checkout — DemoShop (Demo)" />
            <h1 className="text-3xl font-bold">Checkout</h1>
            <p className="mt-1 text-sm text-slate-500">
                Cash on Delivery (COD) — পণ্য হাতে পেয়ে টাকা দিন। সব data নমুনা (demo)।
            </p>

            <div className="mt-6 grid gap-6 md:grid-cols-2">
                <div className="rounded-2xl bg-white p-6 shadow-sm">
                    <h2 className="text-lg font-bold">আপনার তথ্য</h2>
                    <Form action="/checkout" method="post" className="mt-4 space-y-4">
                        {({ errors, processing }) => (
                            <>
                                <div>
                                    <label className="text-sm font-semibold" htmlFor="customer_name">
                                        নাম
                                    </label>
                                    <input
                                        id="customer_name"
                                        name="customer_name"
                                        defaultValue={customerName}
                                        className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2"
                                    />
                                    {errors.customer_name && (
                                        <p className="mt-1 text-sm text-red-600">{errors.customer_name}</p>
                                    )}
                                </div>
                                <div>
                                    <label className="text-sm font-semibold" htmlFor="phone">
                                        মোবাইল নম্বর (01 দিয়ে শুরু, 11 অঙ্ক)
                                    </label>
                                    <input
                                        id="phone"
                                        name="phone"
                                        placeholder="01XXXXXXXXX (demo নম্বর দিন)"
                                        className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2"
                                    />
                                    {errors.phone && (
                                        <p className="mt-1 text-sm text-red-600">{errors.phone}</p>
                                    )}
                                </div>
                                <div>
                                    <label className="text-sm font-semibold" htmlFor="address">
                                        ঠিকানা
                                    </label>
                                    <textarea
                                        id="address"
                                        name="address"
                                        placeholder="বাসা, রোড, এলাকা, জেলা (demo ঠিকানা)"
                                        className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2"
                                    />
                                    {errors.address && (
                                        <p className="mt-1 text-sm text-red-600">{errors.address}</p>
                                    )}
                                </div>
                                <div>
                                    <label className="text-sm font-semibold" htmlFor="coupon_code">
                                        Coupon code (থাকলে)
                                    </label>
                                    <input
                                        id="coupon_code"
                                        name="coupon_code"
                                        defaultValue={couponCode}
                                        placeholder="যেমন DEMO10"
                                        className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2 uppercase"
                                    />
                                    {errors.coupon_code && (
                                        <p className="mt-1 text-sm text-red-600">{errors.coupon_code}</p>
                                    )}
                                </div>
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="w-full rounded-xl bg-teal-700 px-6 py-3 font-bold text-white disabled:opacity-60"
                                >
                                    Order দিন (COD) — মোট {total} টাকা
                                </button>
                            </>
                        )}
                    </Form>
                </div>

                <div className="rounded-2xl bg-white p-6 shadow-sm">
                    <h2 className="text-lg font-bold">Order-এর সারসংক্ষেপ</h2>
                    <div className="mt-4 space-y-2">
                        {items.map((item) => (
                            <p key={item.product_id} className="flex justify-between text-sm">
                                <span>
                                    {item.name} × {item.quantity}
                                </span>
                                <span className="font-semibold">{item.line_total} টাকা</span>
                            </p>
                        ))}
                    </div>
                    <hr className="my-4" />
                    <p className="flex justify-between">
                        <span>Subtotal</span>
                        <span className="font-semibold">{subtotal} টাকা</span>
                    </p>
                    <p className="flex justify-between">
                        <span>Coupon ছাড়{couponCode ? ` (${couponCode})` : ''}</span>
                        <span className="font-semibold text-teal-700">− {discount} টাকা</span>
                    </p>
                    <p className="flex justify-between">
                        <span>Delivery charge</span>
                        <span className="font-semibold">
                            {deliveryCharge === 0 ? 'ফ্রি' : `${deliveryCharge} টাকা`}
                        </span>
                    </p>
                    <p className="mt-2 flex justify-between text-lg font-bold">
                        <span>মোট (COD)</span>
                        <span>{total} টাকা</span>
                    </p>
                    <p className="mt-1 text-sm text-slate-500">
                        Delivery 60 টাকা; ছাড়ের পর 5000 টাকা বা বেশি হলে ফ্রি।
                    </p>

                    <Form action="/checkout" method="get" className="mt-5 flex gap-2">
                        <input
                            name="coupon"
                            defaultValue={couponCode}
                            placeholder="Coupon code যাচাই করুন"
                            className="flex-1 rounded-lg border border-slate-300 px-3 py-2 uppercase"
                        />
                        <button
                            type="submit"
                            className="rounded-lg bg-slate-900 px-4 py-2 font-semibold text-white"
                        >
                            যাচাই
                        </button>
                    </Form>
                    {couponError && (
                        <p className="mt-3 rounded-xl bg-red-100 px-4 py-3 text-red-900">{couponError}</p>
                    )}
                    {discount > 0 && !couponError && (
                        <p className="mt-3 rounded-xl bg-teal-50 px-4 py-3 text-teal-900">
                            {couponCode} coupon-এ {discount} টাকা ছাড় পেয়েছেন।
                        </p>
                    )}
                    <Link href="/cart" className="mt-4 inline-block text-sm font-semibold text-teal-700">
                        Cart-এ ফিরে যান
                    </Link>
                </div>
            </div>
        </ShopLayout>
    );
}
