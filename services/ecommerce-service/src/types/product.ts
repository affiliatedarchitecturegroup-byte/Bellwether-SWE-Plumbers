export interface Product {
  _id?: string;
  sku: string;
  name: string;
  description: string;
  category: string;
  subcategory?: string;
  brand: string;
  price: number;
  compareAtPrice?: number;
  costPrice?: number;
  images: string[];
  specifications: Record<string, any>;
  variants: ProductVariant[];
  inventory: Inventory;
  tags: string[];
  isActive: boolean;
  isFeatured: boolean;
  seoTitle?: string;
  seoDescription?: string;
  weightKg?: number;
  dimensions?: Dimensions;
  createdAt: Date;
  updatedAt: Date;
}

export interface ProductVariant {
  _id?: string;
  name: string;
  sku: string;
  price: number;
  compareAtPrice?: number;
  inventory: Inventory;
  attributes: Record<string, string>; // e.g., { "size": "15mm", "color": "white" }
  images?: string[];
  isActive: boolean;
}

export interface Inventory {
  quantity: number;
  reserved: number;
  available: number;
  lowStockThreshold: number;
  trackInventory: boolean;
}

export interface Dimensions {
  length: number;
  width: number;
  height: number;
  unit: 'mm' | 'cm' | 'm';
}

export interface CreateProductRequest {
  sku: string;
  name: string;
  description: string;
  category: string;
  subcategory?: string;
  brand: string;
  price: number;
  compareAtPrice?: number;
  costPrice?: number;
  images?: string[];
  specifications?: Record<string, any>;
  variants?: Omit<ProductVariant, '_id'>[];
  inventory?: Partial<Inventory>;
  tags?: string[];
  isFeatured?: boolean;
  seoTitle?: string;
  seoDescription?: string;
  weightKg?: number;
  dimensions?: Dimensions;
}

export interface UpdateProductRequest {
  name?: string;
  description?: string;
  category?: string;
  subcategory?: string;
  brand?: string;
  price?: number;
  compareAtPrice?: number;
  costPrice?: number;
  images?: string[];
  specifications?: Record<string, any>;
  variants?: ProductVariant[];
  inventory?: Partial<Inventory>;
  tags?: string[];
  isActive?: boolean;
  isFeatured?: boolean;
  seoTitle?: string;
  seoDescription?: string;
  weightKg?: number;
  dimensions?: Dimensions;
}

export interface ProductResponse {
  _id: string;
  sku: string;
  name: string;
  description: string;
  category: string;
  subcategory?: string;
  brand: string;
  price: number;
  compareAtPrice?: number;
  images: string[];
  specifications: Record<string, any>;
  variants: ProductVariant[];
  inventory: Inventory;
  tags: string[];
  isActive: boolean;
  isFeatured: boolean;
  seoTitle?: string;
  seoDescription?: string;
  weightKg?: number;
  dimensions?: Dimensions;
  createdAt: Date;
  updatedAt: Date;
}

export interface ProductFilter {
  category?: string;
  subcategory?: string;
  brand?: string;
  minPrice?: number;
  maxPrice?: number;
  inStock?: boolean;
  tags?: string[];
  search?: string;
}

export interface ProductSort {
  field: 'name' | 'price' | 'createdAt' | 'updatedAt';
  order: 'asc' | 'desc';
}