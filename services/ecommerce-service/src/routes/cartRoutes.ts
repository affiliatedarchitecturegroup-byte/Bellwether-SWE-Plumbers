import { Router, Request, Response } from 'express';

const router = Router();

// TODO: Implement cart functionality
router.get('/', (req: Request, res: Response) => {
  res.json({ message: 'Cart endpoint - implementation pending' });
});

router.post('/', (req: Request, res: Response) => {
  res.json({ message: 'Add to cart - implementation pending' });
});

export { router as cartRoutes };