import { Head, Link } from '@inertiajs/react';
import ShopLayout from '../layouts/ShopLayout';

interface Category {
    id: number;
    name: string;
    products_count: number;
}

interface Product {
    id: number;
    name: string;
    price: number;
    stock: number;
    image_path: string | null;
    category: { id: number; name: string } | null;
}

interface HomeProps {
    shopName: string;
    categories: Category[];
    latestProducts: Product[];
}

// Class 20: home page — category আর সর্বশেষ product, সব database থেকে।
export default function Home({ shopName, categories, latestProducts }: HomeProps) {
    return (
        <ShopLayout shopName={shopName}>
            <Head title="DemoShop — Home (Demo)" />
            <section className="rounded-3xl bg-slate-900 px-8 py-12 text-white">
                <h1 className="text-4xl font-bold">{shopName}-এ স্বাগতম</h1>
                <p className="mt-3 max-w-2xl text-lg text-slate-300">
                    Laravel Rust দিয়ে বানানো শেখার e-commerce project। সব product নমুনা data,
                    দাম integer টাকায়। Cart আর checkout আসছে পরের class-গুলোতে।
                </p>
                <Link
                    href="/shop"
                    className="mt-6 inline-block rounded-lg bg-teal-600 px-5 py-2.5 font-medium text-white hover:bg-teal-500"
                >
                    সব product দেখুন
                </Link>
            </section>

            <h2 className="mt-10 text-2xl font-bold">Category</h2>
            <div className="mt-4 flex flex-wrap gap-3">
                {categories.map((category) => (
                    <span
                        key={category.id}
                        className="rounded-full bg-white px-4 py-2 font-medium shadow-sm"
                    >
                        {category.name} · {category.products_count}টি product
                    </span>
                ))}
            </div>

            <h2 className="mt-10 text-2xl font-bold">সর্বশেষ product</h2>
            <div className="mt-5 grid gap-5 sm:grid-cols-2 lg:grid-cols-4">
                {latestProducts.map((product) => (
                    <Link key={product.id} href={`/products/${product.id}`} className="block rounded-2xl bg-white p-5 shadow-sm hover:shadow">
                        {product.image_path ? (
                            <img
                                src={`/storage/${product.image_path}`}
                                alt={product.name}
                                className="h-36 w-full rounded-xl object-cover"
                            />
                        ) : (
                            <div className="flex h-36 items-center justify-center rounded-xl bg-gradient-to-br from-slate-900 to-teal-600 text-4xl font-bold text-white">
                                {product.name.charAt(0)}
                            </div>
                        )}
                        <p className="mt-3 text-sm font-medium text-teal-700">
                            {product.category?.name ?? 'No category'}
                        </p>
                        <h3 className="mt-1 text-lg font-semibold">{product.name}</h3>
                        <p className="mt-2 text-2xl font-bold text-teal-700">
                            ৳{product.price.toLocaleString()}
                        </p>
                        <p className="mt-1 text-sm text-slate-500">Stock: {product.stock}</p>
                    </Link>
                ))}
            </div>
        </ShopLayout>
    );
}
