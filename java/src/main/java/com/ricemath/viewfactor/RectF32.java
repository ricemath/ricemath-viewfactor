package com.ricemath.viewfactor;

/**
 * A rectangle in a plane with the sides x0 to x1 and y0 to y1 (single precision).
 *
 * @param x0 first x coordinate
 * @param x1 second x coordinate
 * @param y0 first y coordinate
 * @param y1 second y coordinate
 */
public record RectF32(float x0, float x1, float y0, float y1) {
}
