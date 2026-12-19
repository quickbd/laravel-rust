import { Head, Link } from '@inertiajs/react';
import ShopLayout from '../layouts/ShopLayout';

interface ShopProduct {
    id: number;
    name: string;
    price: number;
    stock: number;
    stock_status: 'out' | 'low' | 'ok';
    image_path: string | null;
    category: string | null;
}

interface Category {
    id: number;
    name: string;
    products_count: number;
}

interface Filters {
    q: string;
    category_id: number | null;
    min_price: number | null;
    max_price: number | null;
    sort: string;
}

// Class 22: customer shop page — খোঁজা, category, দামের range, sort, pagination।
// সব শর্ত ঠিকানার query string-এ থাকে, তাই link share করা যায়, page বদলালেও শর্ত থাকে।
export default function Shop({
    shopName,
    products,
    categories,
    filters,
    pagination,
}: {
    shopName: string;
    products: ShopProduct[];
    categories: Category[];
    filters: Filters;
    pagination: { total: number; per_page: number; current_page: number; last_page: number };
}) {
    const pageUrl = (page: number) => {
        const params = new URLSearchParams();
        if (filters.q) params.set('q', filters.q);
        if (filters.category_id) params.set('category_id', String(filters.category_id));
        if (filters.min_price !== null) params.set('min_price', String(filters.min_price));
        if (filters.max_price !== null) params.set('max_price', String(filters.max_price));
        if (filters.sort) params.set('sort', filters.sort);
        params.set('page', String(page));
        return `/shop?${params.toString()}`;
    };

    const badge = (p: ShopProduct) =>
        p.stock_status === 'out' ? (
            <span className="rounded-full bg-red-100 px-2 py-0.5 text-xs font-semibold text-red-800">
                Stock শেষ
            </span>
        ) : p.stock_status === 'low' ? (
            <span className="rounded-full bg-amber-100 px-2 py-0.5 text-xs font-semibold text-amber-800">
                Stock কম ({p.stock})
            </span>
        ) : (
            <span className="rounded-full bg-teal-50 px-2 py-0.5 text-xs font-semibold text-teal-800">
                Stock আছে
            </span>
        );

    return (
        <ShopLayout shopName={shopName}>
            <Head title="DemoShop — Shop (Demo)" />
            <h1 className="text-3xl font-bold">Shop</h1>
            <p className="mt-1 text-slate-500">
                মোট {pagination.total}টি product · প্রতি পাতায় {pagination.per_page}টি · সব নমুনা data
            </p>

            <div className="mt-6 grid gap-6 lg:grid-cols-[240px_1fr]">
                <aside className="rounded-2xl bg-white p-5 shadow-sm">
                    <h2 className="font-bold">Category</h2>
                    <ul className="mt-3 space-y-2 text-sm">
                        <li>
                            <Link href="/shop" className={!filters.category_id ? 'font-bold text-teal-700' : ''}>
                                সব category
                            </Link>
                        </li>
                        {categories.map((category) => (
                            <li key={category.id}>
                                <Link
                                    href={`/shop?category_id=${category.id}`}
                                    className={filters.category_id === category.id ? 'font-bold text-teal-700' : ''}
                                >
                                    {category.name} ({category.products_count})
                                </Link>
                            </li>
                        ))}
                    </ul>
                </aside>

                <section>
                    <form method="get" action="/shop" className="flex flex-wrap gap-3 rounded-2xl bg-white p-4 shadow-sm">
                        <input
                            name="q"
                            defaultValue={filters.q}
                            placeholder="নাম দিয়ে খুঁজুন"
                            className="rounded-lg border border-slate-300 px-3 py-2"
                        />
                        <input
                            name="min_price"
                            type="number"
                            min="0"
                            defaultValue={filters.min_price ?? ''}
                            placeholder="সর্বনিম্ন দাম"
                            className="w-36 rounded-lg border border-slate-300 px-3 py-2"
                        />
                        <input
                            name="max_price"
                            type="number"
                            min="0"
                            defaultValue={filters.max_price ?? ''}
                            placeholder="সর্বোচ্চ দাম"
                            className="w-36 rounded-lg border border-slate-300 px-3 py-2"
                        />
                        <select name="sort" defaultValue={filters.sort || 'newest'} className="rounded-lg border border-slate-300 px-3 py-2">
                            <option value="newest">সর্বশেষ আগে</option>
                            <option value="price_asc">দাম কম থেকে বেশি</option>
                            <option value="price_desc">দাম বেশি থেকে কম</option>
                            <option value="name">নাম অনুযায়ী</option>
                        </select>
                        {filters.category_id && (
                            <input type="hidden" name="category_id" value={filters.category_id} />
                        )}
                        <button type="submit" className="rounded-lg bg-teal-600 px-4 py-2 font-medium text-white hover:bg-teal-500">
                            খুঁজুন
                        </button>
                        <Link href="/shop" className="rounded-lg bg-slate-100 px-4 py-2 font-medium">
                            সব মুছুন
                        </Link>
                    </form>

                    {products.length === 0 ? (
                        <div className="mt-6 rounded-2xl bg-white p-10 text-center shadow-sm">
                            <p className="text-lg font-semibold">কোনো product পাওয়া যায়নি</p>
                            <p className="mt-1 text-slate-500">খোঁজার শব্দ বা দামের সীমা বদলে আবার চেষ্টা করুন।</p>
                            <Link href="/shop" className="mt-4 inline-block rounded-lg bg-teal-600 px-4 py-2 font-medium text-white">
                                সব product দেখুন
                            </Link>
                        </div>
                    ) : (
                        <div className="mt-6 grid gap-5 sm:grid-cols-2 xl:grid-cols-4">
                            {products.map((product) => (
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
                                        {product.category ?? 'No category'}
                                    </p>
                                    <h3 className="mt-1 text-lg font-semibold">{product.name}</h3>
                                    <p className="mt-2 text-2xl font-bold text-teal-700">
                                        ৳{product.price.toLocaleString()}
                                    </p>
                                    <p className="mt-2">{badge(product)}</p>
                                </Link>
                            ))}
                        </div>
                    )}

                    {pagination.last_page > 1 && (
                        <nav className="mt-8 flex flex-wrap gap-2">
                            {Array.from({ length: pagination.last_page }, (_, i) => i + 1).map((page) => (
                                <Link
                                    key={page}
                                    href={pageUrl(page)}
                                    className={
                                        page === pagination.current_page
                                            ? 'rounded-lg bg-teal-600 px-4 py-2 font-medium text-white'
                                            : 'rounded-lg bg-white px-4 py-2 font-medium shadow-sm'
                                    }
                                >
                                    {page}
                                </Link>
                            ))}
                        </nav>
                    )}
                </section>
            </div>
        </ShopLayout>
    );
}
