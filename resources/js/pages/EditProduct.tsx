import { Form, Head } from '@inertiajs/react';
import ShopLayout from '../layouts/ShopLayout';

interface Product {
    id: number;
    name: string;
    price: number;
    stock: number;
    category_id: number | null;
    image_path: string | null;
}

interface Category {
    id: number;
    name: string;
}

export default function EditProduct({
    shopName,
    product,
    categories,
}: {
    shopName: string;
    product: Product;
    categories: Category[];
}) {
    return (
        <ShopLayout shopName={shopName}>
            <Head title="Edit Product (Demo)" />
            <h1 className="text-4xl font-bold text-slate-900">Edit Product</h1>
            <p className="mt-2 text-lg text-slate-600">
                Demo data — update করলে database-এর row বদলে যাবে
            </p>

            <Form
                action={`/products/${product.id}/update`}
                method="post"
                encType="multipart/form-data"
                className="mt-8 max-w-xl space-y-5 rounded-2xl bg-white p-6 shadow-sm"
            >
                {({ errors, processing }) => (
                    <>
                        <div>
                            <label htmlFor="name" className="font-medium">Product name</label>
                            <input id="name" name="name" defaultValue={product.name} className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2" />
                            {errors.name && <p className="mt-1 text-sm text-red-600">{errors.name}</p>}
                        </div>
                        <div>
                            <label htmlFor="price" className="font-medium">Price (taka)</label>
                            <input id="price" name="price" type="number" defaultValue={product.price} className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2" />
                            {errors.price && <p className="mt-1 text-sm text-red-600">{errors.price}</p>}
                        </div>
                        <div>
                            <label htmlFor="stock" className="font-medium">Stock</label>
                            <input id="stock" name="stock" type="number" defaultValue={product.stock} className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2" />
                            {errors.stock && <p className="mt-1 text-sm text-red-600">{errors.stock}</p>}
                        </div>
                        <div>
                            <label htmlFor="category_id" className="font-medium">Category</label>
                            <select
                                id="category_id"
                                name="category_id"
                                defaultValue={product.category_id ?? ''}
                                className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2"
                            >
                                <option value="">Category বাছুন</option>
                                {categories.map((c) => (
                                    <option key={c.id} value={c.id}>{c.name}</option>
                                ))}
                            </select>
                            {errors.category_id && (
                                <p className="mt-1 text-sm text-red-600">{errors.category_id}</p>
                            )}
                        </div>
                        <div>
                            <label htmlFor="image" className="font-medium">
                                নতুন ছবি (না দিলে পুরনোটাই থাকবে, সর্বোচ্চ 2 MB)
                            </label>
                            <input
                                id="image"
                                name="image"
                                type="file"
                                accept="image/*"
                                className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2"
                            />
                            {errors.image && <p className="mt-1 text-sm text-red-600">{errors.image}</p>}
                        </div>
                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded-lg bg-slate-900 px-5 py-2.5 font-medium text-white hover:bg-teal-700 disabled:opacity-50"
                        >
                            {processing ? 'Updating...' : 'Update product'}
                        </button>
                    </>
                )}
            </Form>

            {/* Class 18: product-এর ছবি upload — শুধু admin, সর্বোচ্চ 2 MB */}
            <div className="mt-8 max-w-xl space-y-4 rounded-2xl bg-white p-6 shadow-sm">
                <h2 className="text-xl font-semibold">Product image</h2>
                {product.image_path ? (
                    <img
                        src={`/storage/${product.image_path}`}
                        alt={product.name}
                        className="h-40 rounded-lg object-cover"
                    />
                ) : (
                    <p className="text-slate-600">এখনো কোনো ছবি নেই</p>
                )}
                {/* ছবি বদল এখন উপরের edit form-এই (Class 21) */}
                <Form
                    action={`/products/${product.id}/image`}
                    method="post"
                    encType="multipart/form-data"
                >
                    {({ errors, processing }) => (
                        <div className="space-y-3">
                            <input
                                name="image"
                                type="file"
                                accept="image/*"
                                className="w-full rounded-lg border border-slate-300 px-3 py-2"
                            />
                            {errors.image && (
                                <p className="text-sm text-red-600">{errors.image}</p>
                            )}
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-lg bg-teal-700 px-5 py-2.5 font-medium text-white hover:bg-teal-800 disabled:opacity-50"
                            >
                                {processing ? 'Uploading...' : 'Upload image'}
                            </button>
                        </div>
                    )}
                </Form>
            </div>

            <Form
                action={`/products/${product.id}/delete`}
                method="post"
                className="mt-6 max-w-xl rounded-2xl border border-red-200 bg-red-50 p-6"
                onSubmit={(event) => {
                    if (!window.confirm(`Delete ${product.name}? This cannot be undone.`)) {
                        event.preventDefault();
                    }
                }}
            >
                {({ processing }) => (
                    <>
                        <p className="font-medium text-red-800">
                            Delete করলে row মুছে যাবে, ফেরত আনা যাবে না।
                        </p>
                        <button
                            type="submit"
                            disabled={processing}
                            className="mt-3 rounded-lg bg-red-700 px-5 py-2.5 font-medium text-white hover:bg-red-800 disabled:opacity-50"
                        >
                            {processing ? 'Deleting...' : 'Delete product'}
                        </button>
                    </>
                )}
            </Form>
        </ShopLayout>
    );
}
