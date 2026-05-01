import { Router } from 'express';
import { UserController } from '../controllers/userController';
import { UserModel } from '../models/userModel';
import { authenticateToken } from '../middleware/auth';
import { Pool } from 'pg';
import { config } from '../config/config';

const router = Router();

// Initialize database connection
const pool = new Pool({
  host: config.database.host,
  port: config.database.port,
  database: config.database.database,
  user: config.database.user,
  password: config.database.password,
  ssl: config.database.ssl,
});

// Initialize model and controller
const userModel = new UserModel(pool);
const userController = new UserController(userModel);

// Routes
router.post('/', (req, res) => userController.createUser(req, res)); // Public for user creation
router.get('/me', authenticateToken, (req, res) => userController.getCurrentUser(req, res));
router.get('/:id', authenticateToken, (req, res) => userController.getUser(req, res));
router.put('/:id', authenticateToken, (req, res) => userController.updateUser(req, res));
router.delete('/:id', authenticateToken, (req, res) => userController.deleteUser(req, res));

export { router as userRoutes };