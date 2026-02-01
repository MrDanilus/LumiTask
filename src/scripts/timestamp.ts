export function timeStampToLocal(timestamp: string, seconds: boolean): string{
  const date = new Date(Date.parse(timestamp));
  console.log(date);
  return `${date.getFullYear()}\
.${('0' + (date.getMonth()+1)).slice(-2)}\
.${('0' + (date.getDay()+1)).slice(-2)}\
 ${('0' + date.getHours()).slice(-2)}\
:${('0' + date.getMinutes()).slice(-2)}`
+ (seconds ? `:${('0' + date.getSeconds()).slice(-2)}` : '')
}