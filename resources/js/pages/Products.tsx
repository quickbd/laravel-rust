import { Head, Link } from '@inertiajs/react';
import ShopLayout from '../layouts/ShopLayout';

interface Product {
    id: number;
    name: string;
    price: number;
    stock: number;
    image_path: string | null;
    category: { id: number; name: string } | null;
}

interface ProductsProps {
    shopName: string;
    products: Product[];
}

export default function Products({ shopName, products }: ProductsProps) {
    return (
        <ShopLayout shopName={shopName}>
            <Head title="DemoShop Products" />
            <h1 className="text-4xl font-bold text-slate-900">Products</h1>
            <p className="mt-2 text-lg text-slate-600">
                Rust handler থেকে props হয়ে আসা demo product তালিকা
            </p>
            <div className="mt-8 grid gap-5 sm:grid-cols-2 lg:grid-cols-4">
                {products.map((product) => (
                    <article key={product.id} className="rounded-2xl bg-white p-5 shadow-sm">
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
                        <h2 className="mt-1 text-lg font-semibold">{product.name}</h2>
                        <p className="mt-2 text-2xl font-bold text-teal-700">
                            ৳{product.price.toLocaleString()}
                        </p>
                        <p className="mt-1 text-sm text-slate-500">Stock: {product.stock}</p>
                        <Link
                            href={`/products/${product.id}`}
                            className="mt-4 block rounded-lg bg-slate-900 px-4 py-2.5 text-center font-medium text-white hover:bg-teal-700"
                        >
                            View product
                        </Link>
                    </article>
                ))}
            </div>
        </ShopLayout>
    );
}
