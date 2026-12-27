/**
 * three.js moves a shape's points one at a time through accessors that serve every kind of attribute
 * (`fromBufferAttribute`, `getX`, `setXYZ`). Over the many shapes the scenes here build that was 100 to 160 ms a load
 * at phone size with the processor slowed four times, part of most of the long tasks that built them. For the plain
 * three-number 32-bit attributes nearly every shape has, this does the same sums in the same order on the array itself,
 * so every number comes out the same to the bit; any other attribute goes three.js's own way.
 */
import { BufferAttribute, type Matrix3, type Matrix4 } from "three";

const proto = BufferAttribute.prototype;
/** three.js's own, for attributes this leaves alone and for the tests. */
export const original = { applyMatrix4: proto.applyMatrix4, applyNormalMatrix: proto.applyNormalMatrix };

const plain = (a: BufferAttribute) => a.itemSize === 3 && !a.normalized && a.array instanceof Float32Array;

// As Vector3.applyMatrix4 does it, with w.
proto.applyMatrix4 = function (this: BufferAttribute, m: Matrix4) {
  if (!plain(this)) return original.applyMatrix4.call(this, m);
  const a = this.array as Float32Array;
  const e = m.elements;
  for (let i = 0, n = this.count * 3; i < n; i += 3) {
    const x = a[i]!;
    const y = a[i + 1]!;
    const z = a[i + 2]!;
    const w = 1 / (e[3]! * x + e[7]! * y + e[11]! * z + e[15]!);
    a[i] = (e[0]! * x + e[4]! * y + e[8]! * z + e[12]!) * w;
    a[i + 1] = (e[1]! * x + e[5]! * y + e[9]! * z + e[13]!) * w;
    a[i + 2] = (e[2]! * x + e[6]! * y + e[10]! * z + e[14]!) * w;
  }
  return this;
} as typeof proto.applyMatrix4;

// As Vector3.applyNormalMatrix does it: applyMatrix3, then times one over the length (or over 1 for none).
proto.applyNormalMatrix = function (this: BufferAttribute, m: Matrix3) {
  if (!plain(this)) return original.applyNormalMatrix.call(this, m);
  const a = this.array as Float32Array;
  const e = m.elements;
  for (let i = 0, n = this.count * 3; i < n; i += 3) {
    const x0 = a[i]!;
    const y0 = a[i + 1]!;
    const z0 = a[i + 2]!;
    const x = e[0]! * x0 + e[3]! * y0 + e[6]! * z0;
    const y = e[1]! * x0 + e[4]! * y0 + e[7]! * z0;
    const z = e[2]! * x0 + e[5]! * y0 + e[8]! * z0;
    const s = 1 / (Math.sqrt(x * x + y * y + z * z) || 1);
    a[i] = x * s;
    a[i + 1] = y * s;
    a[i + 2] = z * s;
  }
  return this;
} as typeof proto.applyNormalMatrix;
