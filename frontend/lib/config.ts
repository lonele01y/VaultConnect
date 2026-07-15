/**
 * lib/config.ts
 *
 * Single source of truth for network + contract addresses. Values come from
 * NEXT_PUBLIC_* env vars when present, otherwise fall back to the live
 * VaultConnect testnet deployment so the static build works with no env config
 * (e.g. on Cloudflare Pages/Workers where env vars may not be set at build time).
 * All values are public.
 */
export const NETWORK_PASSPHRASE = 'Test SDF Network ; September 2015'; // Networks.TESTNET

export const SOROBAN_RPC_URL =
  process.env.NEXT_PUBLIC_SOROBAN_RPC_URL || 'https://soroban-testnet.stellar.org';
export const HORIZON_URL =
  process.env.NEXT_PUBLIC_HORIZON_URL || 'https://horizon-testnet.stellar.org';

export const POOL_CONTRACT =
  process.env.NEXT_PUBLIC_POOL_CONTRACT_ADDRESS ||
  'CD24SHZ3GI47CO4TCDYJSW22ZZOJJY7HLFG65SEW5GO7QUSZWCP3EOGD';
export const TOKEN_CONTRACT =
  process.env.NEXT_PUBLIC_TOKEN_CONTRACT_ADDRESS ||
  'CAA56KX3R2SYSTV3LYCEKKQNXETRYARTTEPECBC7VTPOT6SNUOQ5XULN';
export const XLM_CONTRACT =
  process.env.NEXT_PUBLIC_XLM_CONTRACT_ADDRESS ||
  'CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC';
export const VCT_ISSUER =
  process.env.NEXT_PUBLIC_VCT_ISSUER ||
  'GAG2MJNDDC7HTRWR3C5NXJQTJ4PJ3QC2WB4HORBEW74I3IOK6QNW2DCH';
