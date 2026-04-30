import { Router } from 'express';
import { ProductController } from '../controllers/productController';

const router = Router();
const productController = new ProductController();

// Routes
router.get('/', (req, res) => productController.listProducts(req, res));
router.post('/', (req, res) => productController.createProduct(req, res));
router.get('/:id', (req, res) => productController.getProduct(req, res));
router.put('/:id', (req, res) => productController.updateProduct(req, res));
router.delete('/:id', (req, res) => productController.deleteProduct(req, res));

export { router as productRoutes };