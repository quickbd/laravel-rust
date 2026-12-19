import { Form, Head, Link } from '@inertiajs/react';
import { useState } from 'react';
import ShopLayout from '../layouts/ShopLayout';

interface Product {
    id: number;
    name: string;
    price: number;
    stock: number;
    stock_status: 'out' | 'low' | 'ok';
    image_path: string | null;
    category: { id: number; name: string } | null;
}

interface Related {
    id: number;
    name: string;
    price: number;
    stock: number;
    stock_status: 'out' | 'low' | 'ok';
    image_path: string | null;
    category: string | null;
}

// Class 23: product details — বড় ছবি, দাম, stock, quantity বাছাই,
// একই category-র related product। Class 24: Add to Cart এখন আসল —
// quantity session cart-এ save হয়, দাম server database থেকে নেয়।
export default function ProductDetails({
    shopName,
    product,
    relatedProducts,
}: {
    shopName: string;
    product: Product;
    relatedProducts: Related[];
}) {
    const [quantity, setQuantity] = useState(1);
    const out = product.stock_status === 'out';
    const maxQuantity = Math.max(product.stock, 0);

    const badge =
        product.stock_status === 'out' ? (
            <span className="rounded-full bg-red-100 px-3 py-1 text-sm font-semibold text-red-800">
                Stock শেষ
            </span>
        ) : product.stock_status === 'low' ? (
            <span className="rounded-full bg-amber-100 px-3 py-1 text-sm font-semibold text-amber-800">
                Stock কম — মাত্র {product.stock}টি বাকি
            </span>
        ) : (
            <span className="rounded-full bg-teal-50 px-3 py-1 text-sm font-semibold text-teal-800">
                Stock আছে ({product.stock}টি)
            </span>
        );

    return (
        <ShopLayout shopName={shopName}>
            <Head title={`${product.name} — DemoShop (Demo)`} />
            {/* Breadcrumb: কোথা থেকে এলাম, category-তে ফিরে যাওয়ার পথ */}
            <nav className="text-sm text-slate-500">
                <Link href="/" className="hover:text-teal-700">Home</Link>
                {' / '}
                <Link href="/shop" className="hover:text-teal-700">Shop</Link>
                {product.category && (
                    <>
                        {' / '}
                        <Link
                            href={`/shop?category_id=${product.category.id}`}
                            className="hover:text-teal-700"
                        >
                            {product.category.name}
                        </Link>
                    </>
                )}
                {' / '}
                <span className="font-semibold text-slate-700">{product.name}</span>
            </nav>

            <section className="mt-6 grid gap-8 rounded-2xl bg-white p-6 shadow-sm md:grid-cols-2">
                <div>
                    {product.image_path ? (
                        <img
                            src={`/storage/${product.image_path}`}
                            alt={product.name}
                            className="aspect-square w-full rounded-2xl object-cover"
                        />
                    ) : (
                        <div className="flex aspect-square w-full items-center justify-center rounded-2xl bg-teal-50 text-8xl font-bold text-teal-700">
                            {product.name.charAt(0)}
                        </div>
                    )}
                    <p className="mt-2 text-xs text-slate-400">নমুনা ছবি / demo data</p>
                </div>
                <div>
                    <p className="text-sm font-semibold text-teal-700">
                        {product.category ? product.category.name : 'No category'}
                    </p>
                    <h1 className="mt-1 text-3xl font-bold">{product.name}</h1>
                    <p className="mt-3 text-3xl font-bold">{product.price} টাকা</p>
                    <div className="mt-3">{badge}</div>
                    <p className="mt-4 text-slate-600">
                        এটি একটি নমুনা product (demo data)। আসল দোকানে এখানে
                        product-এর বিবরণ, আকার, রং ইত্যাদি থাকবে।
                    </p>

                    <div className="mt-6 flex items-center gap-3">
                        <span className="font-semibold">Quantity</span>
                        <button
                            type="button"
                            disabled={out || quantity <= 1}
                            onClick={() => setQuantity(quantity - 1)}
                            className="h-10 w-10 rounded-lg border border-slate-300 text-lg disabled:opacity-40"
                        >
                            −
                        </button>
                        <span className="w-10 text-center text-lg font-bold">{quantity}</span>
                        <button
                            type="button"
                            disabled={out || quantity >= maxQuantity}
                            onClick={() => setQuantity(quantity + 1)}
                            className="h-10 w-10 rounded-lg border border-slate-300 text-lg disabled:opacity-40"
                        >
                            +
                        </button>
                        <span className="text-sm text-slate-500">
                            মোট {product.price * quantity} টাকা
                        </span>
                    </div>

                    {out ? (
                        <button
                            type="button"
                            disabled
                            className="mt-6 w-full rounded-xl bg-slate-300 px-6 py-3 font-bold text-white"
                        >
                            Stock শেষ — কেনা যাবে না
                        </button>
                    ) : (
                        <Form action={`/cart/add/${product.id}`} method="post">
                            <input type="hidden" name="quantity" value={quantity} />
                            <button
                                type="submit"
                                className="mt-6 w-full rounded-xl bg-teal-700 px-6 py-3 font-bold text-white"
                            >
                                Add to Cart
                            </button>
                        </Form>
                    )}
                    <p className="mt-2 text-sm text-slate-500">
                        Cart-এ শুধু product id আর quantity থাকে — দাম সবসময়
                        database থেকে আসে।
                    </p>
                </div>
            </section>

            <section className="mt-10">
                <h2 className="text-2xl font-bold">Related Products</h2>
                <p className="mt-1 text-slate-500">
                    একই category-র অন্য product — নিজেকে বাদ দিয়ে সর্বোচ্চ ৪টি
                </p>
                {relatedProducts.length === 0 ? (
                    <p className="mt-4 rounded-2xl bg-white p-6 text-slate-500 shadow-sm">
                        এই category-তে আর কোনো product নেই।
                    </p>
                ) : (
                    <div className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                        {relatedProducts.map((item) => (
                            <Link
                                key={item.id}
                                href={`/products/${item.id}`}
                                className="rounded-2xl bg-white p-4 shadow-sm hover:shadow"
                            >
                                {item.image_path ? (
                                    <img
                                        src={`/storage/${item.image_path}`}
                                        alt={item.name}
                                        className="aspect-square w-full rounded-xl object-cover"
                                    />
                                ) : (
                                    <div className="flex aspect-square w-full items-center justify-center rounded-xl bg-teal-50 text-5xl font-bold text-teal-700">
                                        {item.name.charAt(0)}
                                    </div>
                                )}
                                <p className="mt-3 text-xs font-semibold text-teal-700">
                                    {item.category ?? 'No category'}
                                </p>
                                <h3 className="font-bold">{item.name}</h3>
                                <p className="mt-1 font-semibold">{item.price} টাকা</p>
                                <p className="text-sm text-slate-500">
                                    {item.stock_status === 'out'
                                        ? 'Stock শেষ'
                                        : `Stock ${item.stock}টি`}
                                </p>
                            </Link>
                        ))}
                    </div>
                )}
            </section>
        </ShopLayout>
    );
}
