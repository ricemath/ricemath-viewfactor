package com.ricemath.viewfactor;

/**
 * A rectangle in a plane with the sides x0 to x1 and y0 to y1 (double precision).
 *
 * @param x0 first x coordinate
 * @param x1 second x coordinate
 * @param y0 first y coordinate
 * @param y1 second y coordinate
 */
public record Rect(double x0, double x1, double y0, double y1) {
}
