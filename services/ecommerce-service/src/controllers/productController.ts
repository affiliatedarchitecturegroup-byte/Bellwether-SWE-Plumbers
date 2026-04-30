import { Request, Response } from 'express';
import { ProductModel } from '../models/productModel';
import { CreateProductRequest, UpdateProductRequest, ProductResponse, ProductFilter, ProductSort } from '../types/product';
import { logger } from '../utils/logger';
import Joi from 'joi';

export class ProductController {
  // Validation schemas
  private createProductSchema = Joi.object({
    sku: Joi.string().min(1).max(50).required(),
    name: Joi.string().min(1).max(200).required(),
    description: Joi.string().min(1).max(2000).required(),
    category: Joi.string().min(1).max(100).required(),
    subcategory: Joi.string().min(1).max(100).optional(),
    brand: Joi.string().min(1).max(100).required(),
    price: Joi.number().positive().required(),
    compareAtPrice: Joi.number().positive().when('price', {
      is: Joi.exist(),
      then: Joi.number().greater(Joi.ref('price'))
    }).optional(),
    costPrice: Joi.number().positive().optional(),
    images: Joi.array().items(Joi.string().uri()).optional(),
    specifications: Joi.object().optional(),
    variants: Joi.array().items(Joi.object({
      name: Joi.string().required(),
      sku: Joi.string().required(),
      price: Joi.number().positive().required(),
      compareAtPrice: Joi.number().positive().optional(),
      inventory: Joi.object({
        quantity: Joi.number().integer().min(0).default(0),
        reserved: Joi.number().integer().min(0).default(0),
        lowStockThreshold: Joi.number().integer().min(0).default(5),
        trackInventory: Joi.boolean().default(true)
      }).optional(),
      attributes: Joi.object().optional(),
      images: Joi.array().items(Joi.string().uri()).optional(),
      isActive: Joi.boolean().default(true)
    })).optional(),
    inventory: Joi.object({
      quantity: Joi.number().integer().min(0).default(0),
      reserved: Joi.number().integer().min(0).default(0),
      lowStockThreshold: Joi.number().integer().min(0).default(5),
      trackInventory: Joi.boolean().default(true)
    }).optional(),
    tags: Joi.array().items(Joi.string()).optional(),
    isFeatured: Joi.boolean().default(false).optional(),
    seoTitle: Joi.string().max(60).optional(),
    seoDescription: Joi.string().max(160).optional(),
    weightKg: Joi.number().positive().optional(),
    dimensions: Joi.object({
      length: Joi.number().positive().required(),
      width: Joi.number().positive().required(),
      height: Joi.number().positive().required(),
      unit: Joi.string().valid('mm', 'cm', 'm').default('mm')
    }).optional()
  });

  private updateProductSchema = Joi.object({
    name: Joi.string().min(1).max(200).optional(),
    description: Joi.string().min(1).max(2000).optional(),
    category: Joi.string().min(1).max(100).optional(),
    subcategory: Joi.string().min(1).max(100).optional(),
    brand: Joi.string().min(1).max(100).optional(),
    price: Joi.number().positive().optional(),
    compareAtPrice: Joi.number().positive().optional(),
    costPrice: Joi.number().positive().optional(),
    images: Joi.array().items(Joi.string().uri()).optional(),
    specifications: Joi.object().optional(),
    variants: Joi.array().items(Joi.object()).optional(),
    inventory: Joi.object({
      quantity: Joi.number().integer().min(0).optional(),
      reserved: Joi.number().integer().min(0).optional(),
      lowStockThreshold: Joi.number().integer().min(0).optional(),
      trackInventory: Joi.boolean().optional()
    }).optional(),
    tags: Joi.array().items(Joi.string()).optional(),
    isActive: Joi.boolean().optional(),
    isFeatured: Joi.boolean().optional(),
    seoTitle: Joi.string().max(60).optional(),
    seoDescription: Joi.string().max(160).optional(),
    weightKg: Joi.number().positive().optional(),
    dimensions: Joi.object({
      length: Joi.number().positive().optional(),
      width: Joi.number().positive().optional(),
      height: Joi.number().positive().optional(),
      unit: Joi.string().valid('mm', 'cm', 'm').optional()
    }).optional()
  });

  async createProduct(req: Request, res: Response): Promise<void> {
    try {
      const { error, value } = this.createProductSchema.validate(req.body);
      if (error) {
        res.status(400).json({
          error: 'Validation error',
          details: error.details.map(detail => detail.message)
        });
        return;
      }

      // Check if SKU already exists
      const existingProduct = await ProductModel.findOne({ sku: value.sku });
      if (existingProduct) {
        res.status(409).json({ error: 'Product with this SKU already exists' });
        return;
      }

      const product = new ProductModel(value);
      const savedProduct = await product.save();

      const response: ProductResponse = {
        _id: savedProduct._id.toString(),
        sku: savedProduct.sku,
        name: savedProduct.name,
        description: savedProduct.description,
        category: savedProduct.category,
        subcategory: savedProduct.subcategory,
        brand: savedProduct.brand,
        price: savedProduct.price,
        compareAtPrice: savedProduct.compareAtPrice,
        images: savedProduct.images,
        specifications: savedProduct.specifications,
        variants: savedProduct.variants,
        inventory: savedProduct.inventory,
        tags: savedProduct.tags,
        isActive: savedProduct.isActive,
        isFeatured: savedProduct.isFeatured,
        seoTitle: savedProduct.seoTitle,
        seoDescription: savedProduct.seoDescription,
        weightKg: savedProduct.weightKg,
        dimensions: savedProduct.dimensions,
        createdAt: savedProduct.createdAt,
        updatedAt: savedProduct.updatedAt,
      };

      res.status(201).json(response);
    } catch (error) {
      logger.error('Error creating product:', error);
      res.status(500).json({ error: 'Internal server error' });
    }
  }

  async getProduct(req: Request, res: Response): Promise<void> {
    try {
      const { id } = req.params;
      const product = await ProductModel.findById(id);

      if (!product) {
        res.status(404).json({ error: 'Product not found' });
        return;
      }

      const response: ProductResponse = {
        _id: product._id.toString(),
        sku: product.sku,
        name: product.name,
        description: product.description,
        category: product.category,
        subcategory: product.subcategory,
        brand: product.brand,
        price: product.price,
        compareAtPrice: product.compareAtPrice,
        images: product.images,
        specifications: product.specifications,
        variants: product.variants,
        inventory: product.inventory,
        tags: product.tags,
        isActive: product.isActive,
        isFeatured: product.isFeatured,
        seoTitle: product.seoTitle,
        seoDescription: product.seoDescription,
        weightKg: product.weightKg,
        dimensions: product.dimensions,
        createdAt: product.createdAt,
        updatedAt: product.updatedAt,
      };

      res.json(response);
    } catch (error) {
      logger.error('Error getting product:', error);
      res.status(500).json({ error: 'Internal server error' });
    }
  }

  async updateProduct(req: Request, res: Response): Promise<void> {
    try {
      const { id } = req.params;
      const { error, value } = this.updateProductSchema.validate(req.body);

      if (error) {
        res.status(400).json({
          error: 'Validation error',
          details: error.details.map(detail => detail.message)
        });
        return;
      }

      const product = await ProductModel.findByIdAndUpdate(id, value, { new: true, runValidators: true });

      if (!product) {
        res.status(404).json({ error: 'Product not found' });
        return;
      }

      const response: ProductResponse = {
        _id: product._id.toString(),
        sku: product.sku,
        name: product.name,
        description: product.description,
        category: product.category,
        subcategory: product.subcategory,
        brand: product.brand,
        price: product.price,
        compareAtPrice: product.compareAtPrice,
        images: product.images,
        specifications: product.specifications,
        variants: product.variants,
        inventory: product.inventory,
        tags: product.tags,
        isActive: product.isActive,
        isFeatured: product.isFeatured,
        seoTitle: product.seoTitle,
        seoDescription: product.seoDescription,
        weightKg: product.weightKg,
        dimensions: product.dimensions,
        createdAt: product.createdAt,
        updatedAt: product.updatedAt,
      };

      res.json(response);
    } catch (error) {
      logger.error('Error updating product:', error);
      res.status(500).json({ error: 'Internal server error' });
    }
  }

  async deleteProduct(req: Request, res: Response): Promise<void> {
    try {
      const { id } = req.params;
      const product = await ProductModel.findByIdAndDelete(id);

      if (!product) {
        res.status(404).json({ error: 'Product not found' });
        return;
      }

      res.status(204).send();
    } catch (error) {
      logger.error('Error deleting product:', error);
      res.status(500).json({ error: 'Internal server error' });
    }
  }

  async listProducts(req: Request, res: Response): Promise<void> {
    try {
      const {
        page = '1',
        limit = '20',
        category,
        subcategory,
        brand,
        minPrice,
        maxPrice,
        inStock,
        tags,
        search,
        sortBy = 'createdAt',
        sortOrder = 'desc'
      } = req.query;

      const pageNum = parseInt(page as string, 10);
      const limitNum = parseInt(limit as string, 10);
      const skip = (pageNum - 1) * limitNum;

      // Build filter
      const filter: any = { isActive: true };

      if (category) filter.category = category;
      if (subcategory) filter.subcategory = subcategory;
      if (brand) filter.brand = brand;
      if (minPrice || maxPrice) {
        filter.price = {};
        if (minPrice) filter.price.$gte = parseFloat(minPrice as string);
        if (maxPrice) filter.price.$lte = parseFloat(maxPrice as string);
      }
      if (inStock === 'true') filter['inventory.available'] = { $gt: 0 };
      if (tags) filter.tags = { $in: (tags as string).split(',') };
      if (search) filter.$text = { $search: search as string };

      // Build sort
      const sort: any = {};
      sort[sortBy as string] = sortOrder === 'desc' ? -1 : 1;

      const products = await ProductModel
        .find(filter)
        .sort(sort)
        .skip(skip)
        .limit(limitNum)
        .lean();

      const total = await ProductModel.countDocuments(filter);

      const responses: ProductResponse[] = products.map(product => ({
        _id: (product._id as any).toString(),
        sku: product.sku,
        name: product.name,
        description: product.description,
        category: product.category,
        subcategory: product.subcategory,
        brand: product.brand,
        price: product.price,
        compareAtPrice: product.compareAtPrice,
        images: product.images,
        specifications: product.specifications,
        variants: product.variants,
        inventory: product.inventory,
        tags: product.tags,
        isActive: product.isActive,
        isFeatured: product.isFeatured,
        seoTitle: product.seoTitle,
        seoDescription: product.seoDescription,
        weightKg: product.weightKg,
        dimensions: product.dimensions,
        createdAt: product.createdAt,
        updatedAt: product.updatedAt,
      }));

      res.json({
        products: responses,
        pagination: {
          page: pageNum,
          limit: limitNum,
          total,
          pages: Math.ceil(total / limitNum)
        }
      });
    } catch (error) {
      logger.error('Error listing products:', error);
      res.status(500).json({ error: 'Internal server error' });
    }
  }
}