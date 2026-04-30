import { Pool } from 'pg';
import { User, CreateUserRequest, UpdateUserRequest } from '../types/user';
import { logger } from '../utils/logger';

export class UserModel {
  constructor(private db: Pool) {}

  async create(userData: CreateUserRequest): Promise<User> {
    const query = `
      INSERT INTO users (
        email, first_name, last_name, phone, address,
        preferences, active, email_verified, created_at, updated_at
      )
      VALUES ($1, $2, $3, $4, $5, $6, $7, $8, NOW(), NOW())
      RETURNING id, email, first_name, last_name, phone, address,
                preferences, active, email_verified, created_at, updated_at
    `;

    const values = [
      userData.email,
      userData.firstName,
      userData.lastName,
      userData.phone,
      JSON.stringify(userData.address),
      JSON.stringify(userData.preferences || {
        notifications: { email: true, sms: false, push: true },
        language: 'en',
        timezone: 'Africa/Johannesburg'
      }),
      true, // active
      false // email_verified
    ];

    try {
      const result = await this.db.query(query, values);
      const row = result.rows[0];

      return {
        id: row.id,
        email: row.email,
        firstName: row.first_name,
        lastName: row.last_name,
        phone: row.phone,
        address: row.address ? JSON.parse(row.address) : undefined,
        preferences: JSON.parse(row.preferences),
        active: row.active,
        emailVerified: row.email_verified,
        createdAt: new Date(row.created_at),
        updatedAt: new Date(row.updated_at)
      };
    } catch (error) {
      logger.error('Error creating user:', error);
      throw new Error('Failed to create user');
    }
  }

  async findById(id: string): Promise<User | null> {
    const query = `
      SELECT id, email, first_name, last_name, avatar, phone, address,
             preferences, active, email_verified, created_at, updated_at
      FROM users WHERE id = $1
    `;

    try {
      const result = await this.db.query(query, [id]);
      if (result.rows.length === 0) {
        return null;
      }

      const row = result.rows[0];
      return {
        id: row.id,
        email: row.email,
        firstName: row.first_name,
        lastName: row.last_name,
        avatar: row.avatar,
        phone: row.phone,
        address: row.address ? JSON.parse(row.address) : undefined,
        preferences: JSON.parse(row.preferences),
        active: row.active,
        emailVerified: row.email_verified,
        createdAt: new Date(row.created_at),
        updatedAt: new Date(row.updated_at)
      };
    } catch (error) {
      logger.error('Error finding user by ID:', error);
      throw new Error('Failed to find user');
    }
  }

  async findByEmail(email: string): Promise<User | null> {
    const query = `
      SELECT id, email, first_name, last_name, avatar, phone, address,
             preferences, active, email_verified, created_at, updated_at
      FROM users WHERE email = $1
    `;

    try {
      const result = await this.db.query(query, [email]);
      if (result.rows.length === 0) {
        return null;
      }

      const row = result.rows[0];
      return {
        id: row.id,
        email: row.email,
        firstName: row.first_name,
        lastName: row.last_name,
        avatar: row.avatar,
        phone: row.phone,
        address: row.address ? JSON.parse(row.address) : undefined,
        preferences: JSON.parse(row.preferences),
        active: row.active,
        emailVerified: row.email_verified,
        createdAt: new Date(row.created_at),
        updatedAt: new Date(row.updated_at)
      };
    } catch (error) {
      logger.error('Error finding user by email:', error);
      throw new Error('Failed to find user');
    }
  }

  async update(id: string, updateData: UpdateUserRequest): Promise<User | null> {
    const updates: string[] = [];
    const values: any[] = [];
    let paramIndex = 1;

    if (updateData.firstName !== undefined) {
      updates.push(`first_name = $${paramIndex++}`);
      values.push(updateData.firstName);
    }
    if (updateData.lastName !== undefined) {
      updates.push(`last_name = $${paramIndex++}`);
      values.push(updateData.lastName);
    }
    if (updateData.phone !== undefined) {
      updates.push(`phone = $${paramIndex++}`);
      values.push(updateData.phone);
    }
    if (updateData.address !== undefined) {
      updates.push(`address = $${paramIndex++}`);
      values.push(JSON.stringify(updateData.address));
    }
    if (updateData.preferences !== undefined) {
      // Merge with existing preferences
      const existingUser = await this.findById(id);
      if (existingUser) {
        const mergedPreferences = { ...existingUser.preferences, ...updateData.preferences };
        updates.push(`preferences = $${paramIndex++}`);
        values.push(JSON.stringify(mergedPreferences));
      }
    }

    if (updates.length === 0) {
      throw new Error('No fields to update');
    }

    updates.push(`updated_at = NOW()`);
    values.push(id);

    const query = `
      UPDATE users
      SET ${updates.join(', ')}
      WHERE id = $${paramIndex}
      RETURNING id, email, first_name, last_name, avatar, phone, address,
                preferences, active, email_verified, created_at, updated_at
    `;

    try {
      const result = await this.db.query(query, values);
      if (result.rows.length === 0) {
        return null;
      }

      const row = result.rows[0];
      return {
        id: row.id,
        email: row.email,
        firstName: row.first_name,
        lastName: row.last_name,
        avatar: row.avatar,
        phone: row.phone,
        address: row.address ? JSON.parse(row.address) : undefined,
        preferences: JSON.parse(row.preferences),
        active: row.active,
        emailVerified: row.email_verified,
        createdAt: new Date(row.created_at),
        updatedAt: new Date(row.updated_at)
      };
    } catch (error) {
      logger.error('Error updating user:', error);
      throw new Error('Failed to update user');
    }
  }

  async delete(id: string): Promise<boolean> {
    const query = 'DELETE FROM users WHERE id = $1';

    try {
      const result = await this.db.query(query, [id]);
      return result.rowCount > 0;
    } catch (error) {
      logger.error('Error deleting user:', error);
      throw new Error('Failed to delete user');
    }
  }
}