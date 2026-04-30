import { Router, Request, Response } from 'express';

const router = Router();

// TODO: Implement order functionality
router.get('/', (req: Request, res: Response) => {
  res.json({ message: 'Orders endpoint - implementation pending' });
});

router.post('/', (req: Request, res: Response) => {
  res.json({ message: 'Create order - implementation pending' });
});

export { router as orderRoutes };