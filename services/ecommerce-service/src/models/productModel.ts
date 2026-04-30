import mongoose, { Schema, Document } from 'mongoose';
import { Product, ProductVariant, Inventory, Dimensions } from '../types/product';

interface IProduct extends Document, Omit<Product, '_id'> {}

const inventorySchema = new Schema<Inventory>({
  quantity: { type: Number, default: 0 },
  reserved: { type: Number, default: 0 },
  available: { type: Number, default: 0 },
  lowStockThreshold: { type: Number, default: 5 },
  trackInventory: { type: Boolean, default: true }
}, { _id: false });

const dimensionsSchema = new Schema<Dimensions>({
  length: { type: Number, required: true },
  width: { type: Number, required: true },
  height: { type: Number, required: true },
  unit: { type: String, enum: ['mm', 'cm', 'm'], default: 'mm' }
}, { _id: false });

const productVariantSchema = new Schema<ProductVariant>({
  name: { type: String, required: true },
  sku: { type: String, required: true },
  price: { type: Number, required: true },
  compareAtPrice: { type: Number },
  inventory: inventorySchema,
  attributes: { type: Map, of: String },
  images: [{ type: String }],
  isActive: { type: Boolean, default: true }
}, { timestamps: true });

const productSchema = new Schema<IProduct>({
  sku: { type: String, required: true, unique: true, index: true },
  name: { type: String, required: true, index: true },
  description: { type: String, required: true },
  category: { type: String, required: true, index: true },
  subcategory: { type: String, index: true },
  brand: { type: String, required: true, index: true },
  price: { type: Number, required: true },
  compareAtPrice: { type: Number },
  costPrice: { type: Number },
  images: [{ type: String }],
  specifications: { type: Map, of: Schema.Types.Mixed },
  variants: [productVariantSchema],
  inventory: inventorySchema,
  tags: [{ type: String, index: true }],
  isActive: { type: Boolean, default: true, index: true },
  isFeatured: { type: Boolean, default: false, index: true },
  seoTitle: { type: String },
  seoDescription: { type: String },
  weightKg: { type: Number },
  dimensions: dimensionsSchema
}, {
  timestamps: true,
  collection: 'products'
});

// Indexes
productSchema.index({ category: 1, subcategory: 1 });
productSchema.index({ brand: 1 });
productSchema.index({ price: 1 });
productSchema.index({ 'inventory.available': 1 });
productSchema.index({ tags: 1 });
productSchema.index({ name: 'text', description: 'text' }); // Full-text search

// Pre-save middleware to calculate available inventory
productSchema.pre('save', function(next) {
  if (this.inventory) {
    this.inventory.available = Math.max(0, this.inventory.quantity - this.inventory.reserved);
  }
  next();
});

export const ProductModel = mongoose.model<IProduct>('Product', productSchema);