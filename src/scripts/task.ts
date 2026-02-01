export interface Task{
  id:          string,
  completed:   boolean,
  name:        string,
  description: string,
  priority:    number,
  created_at:  string,
  updated_at:  string
}
export function priorityToColor(priority: number): string{
  switch (priority) {
    case 1:  return "#FDBA74"
    case 2:  return "#F59E0B"
    case 3:  return "#EA580C"
    case 4:  return "#EF4444"
    default: return "#6B7280"
  }
}