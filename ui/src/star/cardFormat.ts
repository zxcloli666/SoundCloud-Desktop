import type { PayCardField } from '../core/gen/rpc';

export type CardFields = {
  number: string;
  expiry: string;
  cvv: string;
};

export type CardBrand = 'mir' | 'visa' | 'mc' | 'amex' | 'unionpay';

export const EMPTY_CARD: CardFields = { number: '', expiry: '', cvv: '' };

const MAX_YEARS_AHEAD = 20;

export function digitsOf(raw: string): string {
  return raw.replace(/\D/g, '');
}

export function brandOf(number: string): CardBrand | null {
  const d = digitsOf(number);
  if (/^2(20[0-4])/.test(d)) return 'mir';
  if (/^(5[1-5]|222[1-9]|22[3-9]|2[3-6]|27[01]|2720)/.test(d)) return 'mc';
  if (/^3[47]/.test(d)) return 'amex';
  if (/^62/.test(d)) return 'unionpay';
  if (d.startsWith('4')) return 'visa';
  return null;
}

export function cvvLength(number: string): number {
  return brandOf(number) === 'amex' ? 4 : 3;
}

export function formatCardNumber(raw: string): string {
  const d = digitsOf(raw).slice(0, 19);
  if (brandOf(d) === 'amex') {
    return [d.slice(0, 4), d.slice(4, 10), d.slice(10, 15)].filter(Boolean).join(' ');
  }
  return d.replace(/(.{4})/g, '$1 ').trim();
}

export function formatCardExpiry(raw: string, previous = ''): string {
  const d = digitsOf(raw).slice(0, 4);
  if (d.length === 0) return '';
  const month = d.length === 1 && d > '1' ? `0${d}` : d.slice(0, 2);
  const rest = d.length === 1 && d > '1' ? '' : d.slice(2);
  if (rest) return `${month}/${rest}`;
  const deleting = raw.length < previous.length;
  return month.length === 2 && !deleting ? `${month}/` : month;
}

export function formatCardCvv(raw: string, number: string): string {
  return digitsOf(raw).slice(0, cvvLength(number));
}

function luhn(digits: string): boolean {
  let sum = 0;
  for (let i = 0; i < digits.length; i++) {
    let digit = Number(digits[digits.length - 1 - i]);
    if (i % 2 === 1) {
      digit *= 2;
      if (digit > 9) digit -= 9;
    }
    sum += digit;
  }
  return sum % 10 === 0;
}

function validNumber(raw: string): boolean {
  const d = digitsOf(raw);
  return d.length >= 12 && d.length <= 19 && luhn(d);
}

function validExpiry(raw: string, now: Date): boolean {
  const match = /^(\d{2})\/(\d{2})$/.exec(raw);
  if (!match) return false;
  const month = Number(match[1]);
  const year = 2000 + Number(match[2]);
  if (month < 1 || month > 12) return false;
  const thisYear = now.getFullYear();
  if (year > thisYear + MAX_YEARS_AHEAD) return false;
  return year * 12 + month >= thisYear * 12 + now.getMonth() + 1;
}

export function invalidCardFields(card: CardFields, now = new Date()): PayCardField[] {
  const out: PayCardField[] = [];
  if (!validNumber(card.number)) out.push('number');
  if (!validExpiry(card.expiry, now)) out.push('expiry');
  if (card.cvv.length !== cvvLength(card.number)) out.push('cvv');
  return out;
}
