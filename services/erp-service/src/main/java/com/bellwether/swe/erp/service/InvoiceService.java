package com.bellwether.swe.erp.service;

import com.bellwether.swe.erp.dto.InvoiceDto;
import com.bellwether.swe.erp.model.Invoice;
import com.bellwether.swe.erp.model.InvoiceStatus;
import com.bellwether.swe.erp.repository.InvoiceRepository;
import lombok.RequiredArgsConstructor;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.time.LocalDateTime;
import java.util.List;
import java.util.Optional;
import java.util.stream.Collectors;

@Service
@RequiredArgsConstructor
@Transactional
public class InvoiceService {

    private final InvoiceRepository invoiceRepository;

    @Transactional(readOnly = true)
    public List<InvoiceDto> getAllInvoices() {
        return invoiceRepository.findAll().stream()
                .map(this::convertToDto)
                .collect(Collectors.toList());
    }

    @Transactional(readOnly = true)
    public Optional<InvoiceDto> getInvoiceById(String id) {
        return invoiceRepository.findById(id)
                .map(this::convertToDto);
    }

    public InvoiceDto createInvoice(InvoiceDto invoiceDto) {
        Invoice invoice = convertToEntity(invoiceDto);
        invoice.setStatus(InvoiceStatus.DRAFT);
        invoice.setInvoiceNumber(generateInvoiceNumber());

        Invoice savedInvoice = invoiceRepository.save(invoice);
        return convertToDto(savedInvoice);
    }

    public Optional<InvoiceDto> updateInvoice(String id, InvoiceDto invoiceDto) {
        return invoiceRepository.findById(id)
                .map(existingInvoice -> {
                    // Update fields
                    if (invoiceDto.getCustomerName() != null) {
                        existingInvoice.setCustomerName(invoiceDto.getCustomerName());
                    }
                    if (invoiceDto.getNotes() != null) {
                        existingInvoice.setNotes(invoiceDto.getNotes());
                    }
                    if (invoiceDto.getDueAt() != null) {
                        existingInvoice.setDueAt(invoiceDto.getDueAt());
                    }

                    Invoice updatedInvoice = invoiceRepository.save(existingInvoice);
                    return convertToDto(updatedInvoice);
                });
    }

    public boolean deleteInvoice(String id) {
        if (invoiceRepository.existsById(id)) {
            invoiceRepository.deleteById(id);
            return true;
        }
        return false;
    }

    private InvoiceDto convertToDto(Invoice invoice) {
        return InvoiceDto.builder()
                .id(invoice.getId())
                .invoiceNumber(invoice.getInvoiceNumber())
                .customerId(invoice.getCustomerId())
                .customerName(invoice.getCustomerName())
                .status(invoice.getStatus())
                .subtotal(invoice.getSubtotal())
                .taxAmount(invoice.getTaxAmount())
                .totalAmount(invoice.getTotalAmount())
                .notes(invoice.getNotes())
                .issuedAt(invoice.getIssuedAt())
                .dueAt(invoice.getDueAt())
                .paidAt(invoice.getPaidAt())
                .items(invoice.getItems() != null ?
                    invoice.getItems().stream()
                        .map(item -> InvoiceItemDto.builder()
                            .id(item.getId())
                            .description(item.getDescription())
                            .sku(item.getSku())
                            .quantity(item.getQuantity())
                            .unitPrice(item.getUnitPrice())
                            .totalPrice(item.getTotalPrice())
                            .notes(item.getNotes())
                            .build())
                        .collect(Collectors.toList()) : null)
                .createdAt(invoice.getCreatedAt())
                .updatedAt(invoice.getUpdatedAt())
                .build();
    }

    private Invoice convertToEntity(InvoiceDto dto) {
        return Invoice.builder()
                .customerId(dto.getCustomerId())
                .customerName(dto.getCustomerName())
                .subtotal(dto.getSubtotal())
                .taxAmount(dto.getTaxAmount())
                .totalAmount(dto.getTotalAmount())
                .notes(dto.getNotes())
                .dueAt(dto.getDueAt())
                .build();
    }

    private String generateInvoiceNumber() {
        // Simple invoice number generation - in production, use a more robust system
        return "INV-" + System.currentTimeMillis();
    }
}