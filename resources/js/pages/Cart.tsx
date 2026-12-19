import { Form, Head, Link } from '@inertiajs/react';
import ShopLayout from '../layouts/ShopLayout';

interface CartItem {
    product_id: number;
    name: string;
    price: number;
    stock: number;
    image_path: string | null;
    quantity: number;
    line_total: number;
}

// Class 24: cart page — দাম, ছবি, stock সব database থেকে তাজা,
// session-এ ছিল শুধু id আর quantity। Subtotal server-এ হিসাব।
// Class 25: checkout বোতাম এখন আসল — coupon আর COD order ওখানে।
export default function Cart({
    shopName,
    items,
    subtotal,
    removedCount,
}: {
    shopName: string;
    items: CartItem[];
    subtotal: number;
    removedCount: number;
}) {
    return (
        <ShopLayout shopName={shopName}>
            <Head title="Cart — DemoShop (Demo)" />
            <h1 className="text-3xl font-bold">আপনার Cart</h1>
            <p className="mt-1 text-sm text-slate-500">
                সব product নমুনা data (demo) — দাম integer টাকায়, হিসাব server-এ।
            </p>
            {removedCount > 0 && (
                <p className="mt-4 rounded-xl bg-amber-100 px-4 py-3 text-amber-900">
                    {removedCount}টি product আর দোকানে নেই, cart থেকে বাদ দেওয়া হয়েছে।
                </p>
            )}

            {items.length === 0 ? (
                <div className="mt-8 rounded-2xl bg-white p-10 text-center shadow-sm">
                    <p className="text-lg font-semibold">Cart খালি</p>
                    <p className="mt-1 text-slate-500">এখনো কোনো product যোগ করা হয়নি।</p>
                    <Link
                        href="/shop"
                        className="mt-5 inline-block rounded-xl bg-teal-700 px-6 py-3 font-bold text-white"
                    >
                        Shop-এ যান
                    </Link>
                </div>
            ) : (
                <>
                    <div className="mt-6 space-y-4">
                        {items.map((item) => (
                            <div
                                key={item.product_id}
                                className="flex flex-wrap items-center gap-4 rounded-2xl bg-white p-4 shadow-sm"
                            >
                                {item.image_path ? (
                                    <img
                                        src={`/storage/${item.image_path}`}
                                        alt={item.name}
                                        className="h-20 w-20 rounded-xl object-cover"
                                    />
                                ) : (
                                    <div className="flex h-20 w-20 items-center justify-center rounded-xl bg-teal-50 text-3xl font-bold text-teal-700">
                                        {item.name.charAt(0)}
                                    </div>
                                )}
                                <div className="min-w-48 flex-1">
                                    <Link
                                        href={`/products/${item.product_id}`}
                                        className="font-bold hover:text-teal-700"
                                    >
                                        {item.name}
                                    </Link>
                                    <p className="text-sm text-slate-500">
                                        {item.price} টাকা × {item.quantity} ={' '}
                                        <span className="font-bold text-slate-800">
                                            {item.line_total} টাকা
                                        </span>{' '}
                                        (stock {item.stock}টি)
                                    </p>
                                </div>
                                <Form
                                    action={`/cart/update/${item.product_id}`}
                                    method="post"
                                    className="flex items-center gap-2"
                                >
                                    <input
                                        name="quantity"
                                        type="number"
                                        min={1}
                                        max={item.stock}
                                        defaultValue={item.quantity}
                                        className="w-20 rounded-lg border border-slate-300 px-3 py-2"
                                    />
                                    <button
                                        type="submit"
                                        className="rounded-lg bg-slate-900 px-4 py-2 font-semibold text-white"
                                    >
                                        Update
                                    </button>
                                </Form>
                                <Form action={`/cart/remove/${item.product_id}`} method="post">
                                    <button
                                        type="submit"
                                        className="rounded-lg bg-red-100 px-4 py-2 font-semibold text-red-800"
                                    >
                                        মোছা
                                    </button>
                                </Form>
                            </div>
                        ))}
                    </div>

                    <div className="mt-6 rounded-2xl bg-white p-6 shadow-sm">
                        <p className="flex justify-between text-lg">
                            <span>Subtotal (মোট)</span>
                            <span className="font-bold">{subtotal} টাকা</span>
                        </p>
                        <p className="mt-1 text-sm text-slate-500">
                            Delivery charge আর coupon checkout page-এ হিসাব হবে।
                        </p>
                        <div className="mt-5 flex flex-wrap gap-3">
                            <Link
                                href="/checkout"
                                className="rounded-xl bg-teal-700 px-6 py-3 font-bold text-white"
                            >
                                Checkout করুন
                            </Link>
                            <Link
                                href="/shop"
                                className="rounded-xl border border-slate-300 px-6 py-3 font-semibold"
                            >
                                আরও কেনাকাটা
                            </Link>
                            <Form action="/cart/clear" method="post">
                                <button
                                    type="submit"
                                    className="rounded-xl bg-red-100 px-6 py-3 font-semibold text-red-800"
                                >
                                    Cart খালি করুন
                                </button>
                            </Form>
                        </div>
                    </div>
                </>
            )}
        </ShopLayout>
    );
}
