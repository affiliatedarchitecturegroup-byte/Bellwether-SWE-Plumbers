import { Router } from 'express';
import { UserController } from '../controllers/userController';
import { UserModel } from '../models/userModel';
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
router.post('/', (req, res) => userController.createUser(req, res));
router.get('/me', (req, res) => userController.getCurrentUser(req, res));
router.get('/:id', (req, res) => userController.getUser(req, res));
router.put('/:id', (req, res) => userController.updateUser(req, res));
router.delete('/:id', (req, res) => userController.deleteUser(req, res));

export { router as userRoutes };