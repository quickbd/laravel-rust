import { Form, Head, usePage } from '@inertiajs/react';
import ShopLayout from '../layouts/ShopLayout';

interface Category {
    id: number;
    name: string;
}

// Class 21: admin create form — নাম, দাম, stock, category বাছাই আর
// ছবি একই form-এ। ছবি না দিলেও চলবে, পরে edit থেকে দেওয়া যাবে।
export default function CreateProduct({
    shopName,
    categories,
}: {
    shopName: string;
    categories: Category[];
}) {
    const { toast } = usePage().flash;

    return (
        <ShopLayout shopName={shopName}>
            <Head title="Add Product (Demo)" />
            <h1 className="text-4xl font-bold text-slate-900">Add Product</h1>
            <p className="mt-2 text-lg text-slate-600">
                Admin form — save করলে database-এ নতুন product যোগ হবে (নমুনা data)
            </p>

            {typeof toast === 'string' && (
                <p className="mt-6 max-w-xl rounded-xl bg-teal-50 px-4 py-3 font-medium text-teal-800">
                    {toast}
                </p>
            )}

            <Form
                action="/products"
                method="post"
                encType="multipart/form-data"
                className="mt-8 max-w-xl space-y-5 rounded-2xl bg-white p-6 shadow-sm"
            >
                {({ errors, processing }) => (
                    <>
                        <div>
                            <label htmlFor="name" className="font-medium">Product name</label>
                            <input id="name" name="name" className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2" />
                            {errors.name && <p className="mt-1 text-sm text-red-600">{errors.name}</p>}
                        </div>
                        <div>
                            <label htmlFor="category_id" className="font-medium">Category</label>
                            <select
                                id="category_id"
                                name="category_id"
                                defaultValue=""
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
                            <label htmlFor="price" className="font-medium">Price (taka)</label>
                            <input id="price" name="price" type="number" className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2" />
                            {errors.price && <p className="mt-1 text-sm text-red-600">{errors.price}</p>}
                        </div>
                        <div>
                            <label htmlFor="stock" className="font-medium">Stock</label>
                            <input id="stock" name="stock" type="number" className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2" />
                            {errors.stock && <p className="mt-1 text-sm text-red-600">{errors.stock}</p>}
                        </div>
                        <div>
                            <label htmlFor="image" className="font-medium">Product image (optional, সর্বোচ্চ 2 MB)</label>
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
                            {processing ? 'Saving...' : 'Save product'}
                        </button>
                    </>
                )}
            </Form>
        </ShopLayout>
    );
}
