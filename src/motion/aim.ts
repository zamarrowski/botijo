import { sound } from '../core/geometry.ts'
import type { Traits } from '../core/traits.ts'
import { wave } from './life.ts'
import type { Pose } from './pose.ts'
import { REST } from './pose.ts'
import type { Beat, StateSpec } from './states.ts'

const BREATH = [0.014, 3.4] as const
const SIDE_YAW = 0.16

export const aim = (spec: StateSpec, traits: Traits, beat: Beat): Pose => {
  const pose: Pose = { ...REST, yaw: traits.side * SIDE_YAW, ...spec.pose }
  const [depth, period] = spec.breath ?? BREATH

  // A breath that takes no time is not a number.
  pose.squash += sound(wave(beat.time, period) * depth)
  spec.motion?.(pose, beat)

  return pose
}
